package Math::RiceMath::Conv::FFI;

use 5.020;
use strict;
use warnings;
use Cwd        qw(abs_path);
use File::Spec ();
use FFI::Platypus 2.00;
use Math::RiceMath::Conv::Error ();

our $VERSION = '0.1.0';

{

    package Math::RiceMath::Conv::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        int32         => 'code',
        uint32        => 'set',
        uint64        => 'expected',
        uint64        => 'found',
        uint64        => 'index',
        double        => 'expected_value',
        double        => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason',
    );
}

{

    package Math::RiceMath::Conv::FFI::Complex;
    use FFI::Platypus::Record;
    record_layout_1( double => 're', double => 'im' );
}

{

    package Math::RiceMath::Conv::FFI::ComplexF32;
    use FFI::Platypus::Record;
    record_layout_1( float => 're', float => 'im' );
}

my $platypus;

sub _default_path {
    my $here = abs_path(__FILE__);
    my @dirs = File::Spec->splitdir($here);
    splice @dirs, -6;
    my $ext = $^O eq 'darwin' ? 'dylib' : 'so';
    return File::Spec->catfile( @dirs, 'target', 'release', "libricemath_conv_capi.$ext" );
}

sub library_path {
    my $default = _default_path();
    my $env     = $ENV{RICEMATH_CONV_LIB};
    my $path    = defined $env && length $env ? $env : $default;
    return $path if -f $path;
    my $given = defined $env && length $env ? $env : '(unset)';
    Math::RiceMath::Conv::Error::LibraryNotFound->throw(
        message => "C library not found: RICEMATH_CONV_LIB=$given; default path $default",
    );
}

sub _platypus {
    return $platypus if defined $platypus;
    my $ffi = FFI::Platypus->new( api => 2, lib => library_path() );
    $ffi->type( 'record(Math::RiceMath::Conv::FFI::Detail)'     => 'detail_t' );
    $ffi->type( 'record(Math::RiceMath::Conv::FFI::Complex)'    => 'complex_t' );
    $ffi->type( 'record(Math::RiceMath::Conv::FFI::ComplexF32)' => 'complex_f32_t' );
    $platypus = $ffi;
    return $platypus;
}

sub function {
    my ( $c_name, $types ) = @_;
    return _platypus()->function( $c_name => $types => 'sint32' );
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv::FFI - Internal FFI::Platypus loader of Math::RiceMath::Conv

=head1 DESCRIPTION

Internal module. It finds the C library, loads it with FFI::Platypus, and
defines the record types of the C header. The library path is the value of
C<RICEMATH_CONV_LIB>, else C<target/release/libricemath_conv_capi.so>
(C<.dylib> on macOS) under the repository root. When the file is missing, it
throws C<Math::RiceMath::Conv::Error::LibraryNotFound>.

=head1 FUNCTIONS

=head2 library_path

Returns the path of the C library or throws.

=head2 function

Takes a C name and a list of argument types. Returns an FFI::Platypus function
object whose return type is a 32-bit code.

=cut
