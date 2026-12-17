package main;
use 5.020;
use strict;
use warnings;
use Carp                                    qw(croak);
use English                                 qw(-no_match_vars);
use FindBin                                 qw($Bin);
use Math::RiceMath::FluidChannel            ();
use Math::RiceMath::FluidChannel::Expansion ();
require Test2::V0;
Test2::V0->import;

# The tables of tests/shapes.rs and tests/sediment.rs exist only in a checkout.
if ( !-f "$Bin/../../tests/data/shapes.tsv" ) {
    plan( skip_all => 'repository checkout required' );
}

# The columns of the sediment table that each function takes.
my %columns = (
    shields_parameter     => [ 0, 2 .. 5 ],
    critical_shear_stress => [ 1 .. 5 ],
    bedload_mpm           => [ 0 .. 5 ],
    bedload_eb            => [ 0 .. 6 ],
);

sub rows {
    my ($table) = @_;
    my $path = "$Bin/../../tests/data/$table.tsv";
    open my $stream, '<', $path or croak "Cannot read $path: $OS_ERROR";
    my @lines = grep { !/\A\#/xms } <$stream>;
    close $stream or croak "Cannot close $path: $OS_ERROR";
    chomp @lines;
    shift @lines;
    return map { [ split /\t/xms ] } @lines;
}

# Given each table row, when the function runs, then it agrees with Rust within the Rust bound.
for my $precision ( [ q{}, 1e-13 ], [ '_f32', 2e-5 ] ) {
    my ( $suffix, $bound ) = @{$precision};
    my $count = 0;
    for my $row ( rows('shapes'), rows('sediment') ) {
        my ( $name, @values ) = @{$row};
        my $want = pop @values;

        # The shapes table pads each row; take the inputs that the function has.
        my @args
            = $columns{$name}          ? @values[ @{ $columns{$name} } ]
            : $name =~ /\Aparabola/xms ? @values[ 0, 1 ]
            : $name =~ /conveyance/xms ? @values[ 0 .. 8 ]
            :                            @values[ 0 .. 5 ];
        my $code = Math::RiceMath::FluidChannel::Expansion->can("$name$suffix");
        my $got  = $code->(@args);
        ok( abs( $got - $want ) <= $bound * abs $want, "$name$suffix @args" );
        $count++;
    }
    is( $count, 64, "row count$suffix" );
}

# Given every export, when counted, then each listed function has both precisions.
is( scalar @Math::RiceMath::FluidChannel::Expansion::EXPORT_OK, 28, 'export count' );

# Given a bad depth, when called, then the typed error names the input.
my $ok    = eval { Math::RiceMath::FluidChannel::Expansion::parabola_area( 1, -1 ); 1 };
my $error = $EVAL_ERROR;
ok( !$ok, 'bad depth throws' );
is( $error->field, 'depth', 'error names depth' );

done_testing();
1;
