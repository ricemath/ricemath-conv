#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;

# The expected bits are the rows of the fixture replay that the gate makes from the Rust
# core (the file named by RICEMATH_CONV_RESULTS). No value is typed in this test.
my $results = $ENV{RICEMATH_CONV_RESULTS};
skip_all 'RICEMATH_CONV_RESULTS is not set' if !defined $results || !-f $results;
skip_all 'FFI::Platypus is not installed' if !eval { require FFI::Platypus; 1 };

require Math::RiceMath::Conv;
require Math::RiceMath::Conv::FFI;

my %MODULE = (
    mode => [qw(output_len fft_len fft_scratch_len oa_block_len oa_scratch_len
            stream_scratch_len wiener_scratch_len)],
    circular => [qw(circular_convolve circular_correlate
            circular_convolve_2d circular_correlate_2d)],
    direct  => [qw(convolve correlate)],
    fftconv => [qw(fftconvolve fftcorrelate)],
);
my %ARGS = (
    output_len => [qw(nx nk mode)],
    fft_len    => [qw(nx nk)],
    fft_scratch_len => [qw(nx nk)],
    oa_block_len    => [qw(nx nk)],
    oa_scratch_len  => [qw(nx nk)],
    stream_scratch_len => [qw(nk block)],
    wiener_scratch_len => [qw(ny)],
    circular_convolve  => [qw(x k out)],
    circular_correlate => [qw(x k out)],
    circular_convolve_2d   => [qw(x rows k k_rows out)],
    circular_correlate_2d  => [qw(x rows k k_rows out)],
    convolve     => [qw(x k mode out)],
    correlate    => [qw(x k mode out)],
    fftconvolve  => [qw(x k mode out scratch)],
    fftcorrelate => [qw(x k mode out scratch)],
);
my @CLASS = qw(Ok InvalidInput NoValue NullPointer Panic UnknownError);

sub doubles {
    my ($text) = @_;
    return () if $text eq q{-};
    return map { unpack 'd>', pack 'H16', $_ } split /,/x, $text;
}

sub load_rows {
    my ($path) = @_;
    my %rows;
    open my $fh, '<', $path;
    while ( my $line = <$fh> ) {
        chomp $line;
        my ( $tag, $type, $name, $case, $args, $out, $status, $field ) = split /\t/x, $line;
        next if $tag ne 'R';
        push @{ $rows{"$type $name"} },
            { args => [ doubles($args) ], out => [ doubles($out) ], status => $status,
            field => $field };
    }
    close $fh;
    return \%rows;
}

sub has_out {
    my ($name) = @_;
    return scalar grep { $_ eq 'out' } @{ $ARGS{$name} };
}

# Splits the flat argument list of a row into the named arguments of the function.
sub named_args {
    my ( $name, @v ) = @_;
    my %arg;
    if ( !has_out($name) ) {
        @arg{ @{ $ARGS{$name} } } = map { int } @v;
        return \%arg;
    }
    $arg{rows}   = int shift @v if $name =~ /_2d\z/x;
    $arg{k_rows} = int shift @v if $name =~ /_2d\z/x;
    $arg{mode}   = int shift @v if $name =~ /\A(?:fft)?(?:convolve|correlate)\z/x;
    my $nx = int shift @v;
    $arg{x} = [ splice @v, 0, $nx ];
    $arg{k} = [@v];
    return \%arg;
}

sub row_args {
    my ( $name, $suffix, $row, $size ) = @_;
    my $arg = named_args( $name, @{ $row->{args} } );
    my $fn  = Math::RiceMath::Conv->can( 'fft_scratch_len' . $suffix );
    $arg->{out} = [ (0) x $size ] if has_out($name);
    if ( $ARGS{$name}[-1] eq 'scratch' ) {
        $arg->{scratch} = [ (0) x $fn->( scalar @{ $arg->{x} }, scalar @{ $arg->{k} } ) ];
    }
    return [ map { $arg->{$_} } @{ $ARGS{$name} } ];
}

sub bits {
    my ( $suffix, @v ) = @_;
    my $fmt = $suffix ? 'f' : 'd>';
    return [ map { unpack 'H*', pack $fmt, $_ } @v ];
}

my $rows = load_rows($results);

for my $module ( sort keys %MODULE ) {
    for my $name ( @{ $MODULE{$module} } ) {
        for my $type (qw(f64 f32)) {
            my $suffix = $type eq 'f32' ? '_f32' : q{};
            my $source = $module eq 'mode' ? 'f64' : $type;
            my @good = grep { $_->{status} == 0 } @{ $rows->{"$source $name"} // [] };
            subtest "Given two valid inputs, when $name$suffix runs, then it returns the Rust bits" => sub {
                ok @good >= 2, 'the fixture replay has two valid rows';
                my $f = Math::RiceMath::Conv->can( $name . $suffix );
                for my $row ( @good[ 0, 1 ] ) {
                    my $in = row_args( $name, $suffix, $row, scalar @{ $row->{out} } );
                    my $count = $f->( @{$in} );
                    my @got = has_out($name)
                        ? @{ $in->[ $ARGS{$name}[-1] eq 'scratch' ? -2 : -1 ] }
                        : ($count);
                    is bits( $suffix, @got ), bits( $suffix, @{ $row->{out} } ), 'bits';
                }
            };
        }
    }
}

for my $module ( sort keys %MODULE ) {
    subtest "Given an invalid input of $module, when it runs, then it throws the C detail" => sub {
        my @bad;
        for my $name ( @{ $MODULE{$module} } ) {
            push @bad, map { [ $name, $_ ] } grep {
                       $_->{status} > 0
                    && ( $_->{status} & 0xFF ) < @CLASS
                    && $_->{field} ne q{-}
            } @{ $rows->{"f64 $name"} // [] };
        }
        ok @bad, 'the fixture replay has an error row';
        my ( $name, $row ) = @{ $bad[0] };
        my $in    = row_args( $name, q{}, $row, 64 );
        my $error = dies { Math::RiceMath::Conv->can($name)->( @{$in} ) };
        my $kind  = $row->{status} & 0xFF;
        isa_ok $error, ["Math::RiceMath::Conv::Error::$CLASS[$kind]"], 'class';
        is $error->status, $row->{status}, 'status';
        is $error->kind,   $kind,          'kind';
        is $error->field,  $row->{field},  'field';
        is $error->position, $row->{status} >= 256 ? ( $row->{status} >> 8 ) - 1 : undef, 'position';
        like "$error", qr/\Q$row->{field}\E/x, 'message';
    };
}

subtest 'Given a missing library, when looked up, then LibraryNotFound names both places' => sub {
    local $ENV{RICEMATH_CONV_LIB} = '/nonexistent/libricemath_conv_capi.so';
    my $error = dies { Math::RiceMath::Conv::FFI::library_path() };
    isa_ok $error, ['Math::RiceMath::Conv::Error::LibraryNotFound'];
    like "$error", qr{/nonexistent/libricemath_conv_capi[.]so}x, 'names the variable path';
    like "$error", qr{target/release/libricemath_conv_capi}x,   'names the default path';
};

subtest 'Given the export list, when read, then every name has POD' => sub {
    open my $fh, '<', $INC{'Math/RiceMath/Conv.pm'};
    my $text = do { local $/ = undef; <$fh> };
    close $fh;
    my @names = @Math::RiceMath::Conv::EXPORT_OK;
    is scalar @names, 30, 'thirty exported names';
    for my $name (@names) {
        like $text, qr/^=head2\s+\Q$name\E$/mx, "POD for $name";
    }
    like $text, qr/^=head1\s+ERRORS$/mx, 'POD for ERRORS';
};

done_testing;
