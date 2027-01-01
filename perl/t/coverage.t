package main;

use strict;
use warnings;

use FindBin qw($Bin);
use File::Spec;
use Test::More;

use Math::RiceMath::FortranIo ();

# Each C function of the header has a Perl function, and the user page and the POD name it.
# The header is read from the repository; the page is perl/README.md.

sub slurp {
    my @path = @_;
    my $path = File::Spec->catfile( $Bin, File::Spec->updir, @path );
    open my $in, '<', $path or die "cannot open $path: $!";
    local $/;
    my $text = <$in>;
    close $in;
    return $text;
}

my $header_path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, 'capi', 'include', 'ricemath_fortranio.h' );
plan skip_all => 'the C header of the repository is not in this archive' if !-f $header_path;

my $header = slurp( File::Spec->updir, 'capi', 'include', 'ricemath_fortranio.h' );
my $module = slurp( 'lib', 'Math', 'RiceMath', 'FortranIo.pm' );
my $page   = slurp('README.md');

# C function (without the prefix) => the name that the POD and the page use.
my %perl = (
    format_parse  => 'Format->parse',
    format_free   => 'Format->DESTROY',
    format_read   => 'Format->read',
    format_write  => 'Format->write',
    records_new   => 'Records->new',
    records_next  => 'Records->next',
    records_free  => 'Records->DESTROY',
    writer_new    => 'Writer->new',
    writer_write  => 'Writer->write',
    writer_bytes  => 'Writer->bytes',
    writer_free   => 'Writer->DESTROY',
);

my @c = $header =~ /^\w+\s+\*?rm_fortranio_(\w+)\(/mg;
cmp_ok( scalar @c, '>=', 28, 'the header has the functions' );

for my $c (@c) {
    my $name = $perl{$c} // $c;
    ok( $page =~ /\Q$name\E/, "the page names $name (C: $c)" );
    my $pod = $name =~ /\A(\w+)->(\w+)\z/ ? $2 : $name;
    ok( $module =~ /^=head2 \Q$pod\E\b/m || $module =~ /^=head2 .*\b\Q$pod\E\b/m, "the POD has a section for $pod" );
    if ( $name =~ /\A(\w+)->(\w+)\z/ ) {
        my ( $class, $method ) = ( "Math::RiceMath::FortranIo::$1", $2 );
        ok( $class->can($method), "the class implements $name (C: $c)" );
    }
    else {
        ok( $module =~ /^sub \Q$name\E\b/m, "the module has the function $name" );
    }
}

done_testing;

1;
