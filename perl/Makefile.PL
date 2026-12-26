use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::FortranIo',
    VERSION_FROM     => 'lib/Math/RiceMath/FortranIo.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/FortranIo.pm',
    LICENSE          => 'perl_5',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {
        'FFI::Platypus' => '2.00',
        'FFI::CheckLib' => 0,
        'Scalar::Util'  => 0,
    },
    TEST_REQUIRES => { 'Test::More' => '0.98', 'File::Temp' => 0 },
    test          => { TESTS => 't/*.t' },
);
