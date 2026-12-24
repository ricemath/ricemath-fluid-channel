package main;
use 5.020;
use strict;
use warnings;
use Carp                         qw(croak);
use English                      qw(-no_match_vars);
use FindBin                      qw($Bin);
use Math::RiceMath::FluidChannel qw(
    flow_area top_width critical_depth alternate_depth sequent_depth specific_energy
    profile_class
);
require Test2::V0;
Test2::V0->import;
if ( !-e "$Bin/../../.git" ) { plan( skip_all => 'repository checkout required' ); }

# Scenarios of tests/features/fluidchannel_perl.feature are proved here.
my %plain = ( flow_area => \&flow_area, top_width => \&top_width );
my @kinds = qw(rect trap tri circ);

sub section {
    my ( $kind, $p1, $p2 ) = @_;
    return [
        { kind => 0, width        => $p1 },
        { kind => 1, bottom_width => $p1, side_slope => $p2 },
        { kind => 2, side_slope   => $p1 },
        { kind => 3, diameter     => $p1 },
    ]->[$kind];
}

sub slurp {
    my ($path) = @_;
    open my $handle, '<', "$Bin/../../$path" or croak "Cannot read $path: $OS_ERROR";
    my $content = do { local $INPUT_RECORD_SEPARATOR = undef; <$handle> };
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $content;
}

# Scenario: Perl matches uncertainty references
my $rows = 0;
for my $line ( slurp('tests/data/uncertain_reference.tsv') =~ /^([^\n]*)$/xmsg ) {
    my ( $name, $kind, $p1, $p2, $depth, @want ) = split /\t/xms, $line;
    next if !$plain{$name};
    my ($index) = grep { $kinds[$_] eq $kind } 0 .. 3;
    my $result
        = $plain{$name}->( section( $index, $p1, $p2 ), { value => $depth, std_dev => 0.01 } );
    my $bits = pack 'd', $plain{$name}->( section( $index, $p1, $p2 ), $depth );
    is( pack( 'd', $result->{value} ), $bits, "$name $kind value bits" );
    for my $slot ( 0 .. 2 ) {
        my $tolerance = 1e-9 * ( abs $want[$slot] > 1e-6 ? abs $want[$slot] : 1e-6 );
        ok( abs( $result->{gradient}[$slot] - $want[$slot] ) <= $tolerance,
            "$name $kind gradient $slot" );
    }
    ok( abs( $result->{std_dev} - abs( $want[2] ) * 0.01 ) <= 1e-12, "$name $kind std_dev" );
    my $exact = $plain{$name}->( section( $index, $p1, $p2 ), { value => $depth, std_dev => 0 } );
    is( $exact->{std_dev}, 0, "$name $kind zero deviation" );
    $rows++;
}
is( $rows, 20, 'rows replayed' );

# Scenario: Perl rejects invalid inputs
my $rect  = { kind => 0, width => 3 };
my $error = dies( sub { flow_area( $rect, bless { nominal => 1 }, 'Math::RiceMath::Uncertain' ) } );
like( "$error", qr/correlation/xms, 'Uncertain object rejected' );
for my $bad ( -1, 9**9**9, 9**9**9 / 9**9**9 ) {
    $error = dies( sub { flow_area( $rect, { value => 0.5, std_dev => $bad } ) } );
    like( "$error", qr/std_dev/xms, 'bad std_dev named' );
}
$error = dies( sub { flow_area( $rect, { value => -1, std_dev => 0.1 } ) } );
like( "$error", qr/invalid_input/xms, 'core reason kept' );

# Scenario: Perl reports input limits
my @warnings;
{
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $result = flow_area( $rect, { value => 0.5, std_dev => 0.3 } );
    is( $result->{value},              flow_area( $rect, 0.5 ), 'full result' );
    is( $result->{warnings}[0]{input}, 'depth',                 'warning names the input' );
    like( $warnings[0], qr/near_limit.*depth/xms, 'carp near_limit' );
    @warnings = ();
    flow_area( $rect, { value => 0.5, std_dev => 0.01 } );
    is( scalar @warnings, 0, 'no warning inside the range' );
}

# Scenario: Perl preserves corner gradients
my $critical = critical_depth( $rect, 2, 9.81 );
{
    local $SIG{__WARN__} = sub { };
    for my $u ( 1e-6, 1e-3, 0.05 ) {
        my $result = sequent_depth( $rect, { value => $critical - $u, std_dev => $u }, 2, 9.81 );
        ok( ( grep { $_->{kind} eq 'near_limit' } @{ $result->{warnings} } ), "near_limit at $u" );
        ok( abs( $result->{std_dev} - abs( $result->{gradient}[2] ) * $u )
                <= 1e-9 * ( 1 + $result->{std_dev} ),
            "scaled gradient at $u"
        );
    }
}

# Scenario: Perl reports unavailable outputs
$error
    = dies( sub { alternate_depth( $rect, { value => $critical, std_dev => 0.001 }, 2, 9.81 ) } );
like( "$error", qr/no_value/xms, 'only output lost raises an error' );
ok( ref alternate_depth( $rect, { value => 0.2, std_dev => 0.0001 }, 2, 9.81 ),
    'normal point is a record' );

# Scenario: Plain Perl calls remain unchanged
is( ref \flow_area( $rect, 0.5 ),         'SCALAR',         'plain result is a number' );
is( pack( 'd', flow_area( $rect, 0.5 ) ), pack( 'd', 1.5 ), 'plain result bits' );
$error
    = dies( sub { profile_class( $rect, { value => 1, std_dev => 0 }, 1, 0.03, 0.001, 1, 9.81 ) } );
like( "$error", qr/does\ not\ accept/xms, 'functions without uncertainty refuse records' );

# Scenario: Perl documents both call forms
my $text     = slurp('docs/perl.md');
my $plain_at = index $text, '## Functions';
my $extra_at = index $text, '## Measured inputs and uncertainty';
ok( $plain_at >= 0 && $extra_at > $plain_at, 'plain usage precedes the uncertainty section' );
like( $text, qr/plain\ calls\ above\ do\ not\ change/xms, 'unchanged-plain-call statement' );
like( $text, qr/independent/xms,                          'independence stated' );
like( $text, qr/g\[i\]/xms,                               'gradient variance stated' );
done_testing();
1;
