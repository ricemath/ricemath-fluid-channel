package main;
use 5.020;
use strict;
use warnings;
use Carp                         qw(croak);
use Cwd                          qw(abs_path);
use English                      qw(-no_match_vars);
use FindBin                      qw($Bin);
use Math::RiceMath::FluidChannel ();
require Test2::V0;
Test2::V0->import;

sub read_text {
    my ($path) = @_;
    open my $stream, '<', $path or croak "Cannot read $path: $OS_ERROR";
    my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$stream> };
    close $stream or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given the document, when the example runs, then every output line matches.
my $document   = read_text("$Bin/../../docs/perl.md");
my $marker     = q{<!-- expected output of perl/examples/example.pl -->};
my ($expected) = $document =~ m{\Q$marker\E\s*```text\n(.*?)```}xms;
ok( defined $expected, 'expected output block exists' );
my $library = abs_path("$Bin/../lib");
open my $example, '-|', $EXECUTABLE_NAME, "-I$library", "$Bin/../examples/example.pl"
    or croak "Cannot run example: $OS_ERROR";
my $output  = do { local $INPUT_RECORD_SEPARATOR = undef; <$example> };
my $success = close $example;
ok( $success, 'example exits successfully' );
my @expected = split /\n/xms, $expected // q{}, -1;
my @actual   = split /\n/xms, $output, -1;
is( scalar @actual, scalar @expected, 'output line count' );

for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}

# Given the example source, when compared, then the document contains it verbatim.
my ($source) = $document =~ m{```perl\n(.*?)```}xms;
is( $source, read_text("$Bin/../examples/example.pl"), 'Perl block equals example script' );

# Given the exports, when checked, then the API table names every precision explicitly.
for my $name (@Math::RiceMath::FluidChannel::EXPORT_OK) {
    ok( $document =~ qr/`\Q$name\E`/xms, "$name is documented" );
}

done_testing();
1;
