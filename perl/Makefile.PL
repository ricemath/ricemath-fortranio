use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::FortranIo',
    VERSION_FROM     => 'lib/Math/RiceMath/FortranIo.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/FortranIo.pm',
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    LICENSE          => 'mit',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {
        'FFI::Platypus' => '2.00',
        'FFI::CheckLib' => 0,
        'Scalar::Util'  => 0,
    },
    TEST_REQUIRES => { 'Test::More' => '0.98', 'File::Temp' => 0 },
    test          => { TESTS => 't/*.t' },
    META_MERGE    => {
        'meta-spec'     => { version => 2 },
        license         => [qw(mit apache_2_0)],
        prereqs         => { runtime => { recommends => { 'Alien::RiceMath' => 0 } } },
        resources       => {
            homepage   => 'https://ricemath.com',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-fortranio.git',
                web  => 'https://github.com/ricemath/ricemath-fortranio',
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-fortranio/issues' },
        },
    },
);
