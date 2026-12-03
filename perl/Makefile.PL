use 5.020;
use strict;
use warnings;
use ExtUtils::MakeMaker qw(WriteMakefile);

WriteMakefile(
    NAME             => 'Math::RiceMath::Conv',
    VERSION_FROM     => 'lib/Math/RiceMath/Conv.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Conv.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => { 'FFI::Platypus' => '2.00' },
    TEST_REQUIRES    => { 'Test2::V0'     => 0 },
    LICENSE          => 'mit',
    META_MERGE       => { license => [qw(mit apache_2_0)] },
);
