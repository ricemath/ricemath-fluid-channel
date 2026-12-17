package main;
use 5.020;
use strict;
use warnings;
use Carp                                    qw(croak);
use English                                 qw(-no_match_vars);
use FindBin                                 qw($Bin);
use Math::RiceMath::FluidChannel::Expansion ();
require Test2::V0;
Test2::V0->import;

# The tables of tests/shapes.rs and tests/sediment.rs exist only in a checkout.
if ( !-f "$Bin/../../tests/data/shapes.tsv" ) { plan( skip_all => 'repository checkout required' ) }

# The columns of each table row that each function takes, by the start of its name.
my %columns = (
    parabola  => [ 0, 1 ],
    compound  => [ 0 .. 8 ],
    shields   => [ 0, 2 .. 5 ],
    critical  => [ 1 .. 5 ],
    bedload   => [ 0 .. 6 ],
);
my @rows;
for my $table (qw(shapes sediment)) {
    open my $stream, '<', "$Bin/../../tests/data/$table.tsv" or croak "$table: $OS_ERROR";
    my ( undef, @lines ) = grep { !/\A\#/xms } <$stream>;
    close $stream or croak "$table: $OS_ERROR";
    chomp @lines;
    push @rows, map { [ split /\t/xms ] } @lines;
}
is( scalar @rows, 64, 'row count' );

# Given each table row, when the function runs, then it agrees with Rust within the Rust bound.
for my $precision ( [ q{}, 1e-13 ], [ '_f32', 2e-5 ] ) {
    my ( $suffix, $bound ) = @{$precision};
    for my $row (@rows) {
        my ( $name, @values ) = @{$row};
        my $want = pop @values;
        my @args = @values[ @{ $columns{ ( split /_/xms, $name )[0] } } ];

        # The shapes table pads each row; bed load by MPM has no viscosity.
        if ( $name =~ /\Acompound_(?!conveyance)/xms ) { splice @args, 6 }
        if ( $name eq 'bedload_mpm' )                  { pop @args }
        my $code = Math::RiceMath::FluidChannel::Expansion->can("$name$suffix");
        ok( abs( $code->(@args) - $want ) <= $bound * abs $want, "$name$suffix @args" );
    }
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
