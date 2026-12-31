package main;

use strict;
use warnings;

use File::Spec;
use File::Temp qw(tempdir);
use FindBin qw($Bin);
use Test::More;

# Runs the example of README.md and compares its output with the text under "Output:".

my $path = File::Spec->catfile( $Bin, File::Spec->updir, 'README.md' );
open my $in, '<', $path or die "cannot open $path: $!";
local $/;
my $text = <$in>;
close $in;

my ($code) = $text =~ /```perl\n(.*?)```/s;
my ($want) = $text =~ /Output:\n\n```text\n(.*?)```/s;
ok( defined $code && defined $want, 'README has an example and its output' );

my $dir  = tempdir( CLEANUP => 1 );
my $file = File::Spec->catfile( $dir, 'example.pl' );
open my $out, '>', $file or die "cannot write $file: $!";
print {$out} $code;
close $out;

my $lib = File::Spec->catdir( $Bin, File::Spec->updir, 'lib' );
my $got = qx{"$^X" "-I$lib" "$file"};
is( $got, $want, 'the example prints the output of the README' );

done_testing;

1;
