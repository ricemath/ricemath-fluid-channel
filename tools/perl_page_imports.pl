#!/usr/bin/env perl
# Adds the import line to each Perl example of docs/perl.md that prints output and has no import.
# Usage: PERL5LIB=... perl -Iperl/lib tools/perl_page_imports.pl docs/perl.md
# Idempotent: a block that already names Math::RiceMath::FluidChannel is left as it is.
use 5.020;
use strict;
use warnings;
use Math::RiceMath::FluidChannel ();

my $path = shift // 'docs/perl.md';
open my $in, '<', $path or die "Cannot read $path: $!\n";
my $text = do { local $/ = undef; <$in> };
close $in or die "Cannot close $path: $!\n";

my @names = sort @Math::RiceMath::FluidChannel::EXPORT_OK;
my $fence = qr/((?:(?!^```).)*?)/xms;
my $added = 0;

$text =~ s{
    ^```perl\n$fence^```\n(\n(?:<!--[^\n]*-->\n)?```text\n)
}{
    my ( $code, $rest ) = ( $1, $2 );
    my $block = "```perl\n$code```\n$rest";
    if ( $code =~ m{use \s+ Math::RiceMath::FluidChannel}xms ) {
        $block;
    }
    else {
        my %seen;
        my @used = grep { $code =~ m{\b\Q$_\E\b}xms && !$seen{$_}++ } @names;
        if ( !@used ) {
            $block;
        }
        else {
            $added++;
            my $import = 'use Math::RiceMath::FluidChannel qw(' . join( q{ }, @used ) . ");\n";
            "```perl\n$import$code```\n$rest";
        }
    }
}gxmse;

open my $out, '>', $path or die "Cannot write $path: $!\n";
print {$out} $text or die "Cannot write $path: $!\n";
close $out         or die "Cannot close $path: $!\n";
say "perl_page_imports: added $added import line(s) to $path";
