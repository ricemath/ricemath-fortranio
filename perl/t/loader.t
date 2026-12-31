package main;

use strict;
use warnings;

use File::Spec;
use File::Temp qw(tempdir);
use Test::More;

use Math::RiceMath::FortranIo ();

# The loader order: the variable, then the system folders, then the target folder; else one clear error.

{
    no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) # the system lookup is replaced
    local *FFI::CheckLib::find_lib = sub { return };
    local $ENV{RICEMATH_FORTRANIO_LIB};
    delete $ENV{RICEMATH_FORTRANIO_LIB};

    my $none = Math::RiceMath::FortranIo::_find_library( target_dirs => [] );
    ok( !defined $none, 'nothing is found when no place has the library' );

    my $dir = tempdir( CLEANUP => 1 );
    my ($name) = Math::RiceMath::FortranIo::_library_names();
    my $file = File::Spec->catfile( $dir, $name );
    open my $out, '>', $file or die "cannot write $file: $!";
    close $out;
    is( Math::RiceMath::FortranIo::_find_library( target_dirs => [$dir] ), $file, 'the target folder is searched' );

    local $ENV{RICEMATH_FORTRANIO_LIB} = $file;
    is( Math::RiceMath::FortranIo::_find_library( target_dirs => [] ), $file, 'the variable comes first' );
}

my @names = Math::RiceMath::FortranIo::_library_names();
is_deeply(
    \@names,
    [ 'libricemath_fortranio_capi.so', 'libricemath_fortranio_capi.dylib', 'ricemath_fortranio_capi.dll' ],
    'names for Linux, macOS and Windows'
);

# With no library, the call dies with one error that names the variable and the packages.
my $code = <<'PERL';
use strict; use warnings;
use FFI::CheckLib ();
{ no warnings q{redefine}; *FFI::CheckLib::find_lib = sub { return }; }
use Math::RiceMath::FortranIo qw(trim);
no warnings q{redefine};
*Math::RiceMath::FortranIo::_target_dirs = sub { return };
eval { trim('a ') };
print ref $@ ? $@->reason : "no error: $@";
PERL
my $lib = $INC{'Math/RiceMath/FortranIo.pm'};
$lib =~ s{Math/RiceMath/FortranIo\.pm\z}{};
local $ENV{RICEMATH_FORTRANIO_LIB} = q{};
my $dir  = tempdir( CLEANUP => 1 );
my $file = File::Spec->catfile( $dir, 'probe.pl' );
open my $out, '>', $file or die "cannot write $file: $!";
print {$out} $code;
close $out;
my $got = qx{"$^X" "-I$lib" "$file" 2>&1};
like( $got, qr/RICEMATH_FORTRANIO_LIB/, 'the error names the variable' );
like( $got, qr/Alien::RiceMath/, 'the error names the package' );

done_testing;

1;
