#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use File::Find qw(find);
use FindBin    qw($RealBin);
use File::Temp qw(tempdir);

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

subtest 'Given missing Test2, when checking syntax, then tests are skipped' => sub {
    open my $gate, '<', "$dist/../tools/gate.sh";
    my $script = do { local $/ = undef; <$gate> };
    close $gate;
    my $start = index $script, 'PATH="$PATH:$HOME/perl5/bin"';
    my $end   = index $script, 'step "Perl: perlcritic', $start;
    ok $start >= 0 && $end > $start, 'Perl syntax step found';
    return if $start < 0 || $end <= $start;
    my $syntax = substr $script, $start, $end - $start;

    my $bin     = tempdir( CLEANUP => 1 );
    my $wrapper = <<'SH';
#!/usr/bin/env bash
if [[ "$1" == '-MTest2::V0' ]]; then exit 1; fi
if [[ "$1" == '-Iperl/lib' && "$3" == *.t ]]; then
  echo 'Test2 test compiled despite missing dependency' >&2
  exit 1
fi
exec "$PERL_GATE_REAL_PERL" "$@"
SH
    open my $shim, '>', "$bin/perl";
    print {$shim} $wrapper;
    close $shim;
    chmod 0755, "$bin/perl";
    local $ENV{PATH}                = "$bin:$ENV{PATH}";
    local $ENV{PERL_GATE_REAL_PERL} = $^X;
    my $program = "set -euo pipefail\n" . 'cd "$1"' . "\nstep() { :; }\n$syntax";
    open my $output, '-|', 'bash', '-c', $program, 'Perl gate syntax', "$dist/..";
    my $text    = do { local $/ = undef; <$output> };
    my $success = close $output;
    ok $success, 'syntax checks succeed without Test2';
    like $text, qr/SKIPPED:\s+Test2::V0/x, 'missing test dependency is reported';
};

done_testing;
