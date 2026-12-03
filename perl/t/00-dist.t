package Math::RiceMath::Conv::Test::Dist;

use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use File::Find qw(find);
use FindBin    qw($RealBin);

my $dist = "$RealBin/..";

subtest 'Given the dist, when loaded, then its module loads' => sub {
    ok lives { require Math::RiceMath::Conv; }, 'module loads';
};

subtest 'Given the dist, when inventoried, then MANIFEST is exact' => sub {
    open my $manifest, '<', "$dist/MANIFEST";
    my @listed = <$manifest>;
    close $manifest;
    chomp @listed;
    my @actual;
    find(
        {   no_chdir => 1,
            wanted   => sub {
                return if !-f $_;
                my $name = $File::Find::name;
                $name =~ s{\A\Q$dist/\E}{}x;
                push @actual, $name;
            },
        },
        $dist,
    );
    is [ sort @listed ], [ sort @actual ], 'every file is listed exactly once';
    for my $name (@listed) {
        ok -f "$dist/$name", "$name exists";
    }
};

subtest 'Given Cargo.toml, when compared, then VERSION agrees' => sub {
    open my $cargo, '<', "$dist/../Cargo.toml";
    my $version;
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\Aversion\s*=\s*"([^"]+)"/x ) {
            $version = $1;
            last;
        }
    }
    close $cargo;
    ok defined $version, 'Cargo version found';
    is $Math::RiceMath::Conv::VERSION, $version, 'Perl and Cargo versions agree';
};

done_testing;

1;
