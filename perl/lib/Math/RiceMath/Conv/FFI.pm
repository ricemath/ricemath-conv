package Math::RiceMath::Conv::FFI;

use 5.020;
use strict;
use warnings;
use Cwd                         qw(abs_path);
use File::Spec                  ();
use Math::RiceMath::Conv::Error ();

our $VERSION = '0.1.0';

# Record layouts of the C header: the detail struct and the two complex structs.
# They are built on first use, so the file compiles where FFI::Platypus is absent.
sub _define_records {
    require FFI::Platypus::Record;
    {

        package Math::RiceMath::Conv::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- Internal records share the loader file.
        FFI::Platypus::Record::record_layout_1(
            sint32        => 'code',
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

        package Math::RiceMath::Conv::FFI::Complex;    ## no critic (Modules::ProhibitMultiplePackages) -- Internal records share the loader file.
        FFI::Platypus::Record::record_layout_1( double => 're', double => 'im' );
    }
    {

        package Math::RiceMath::Conv::FFI::ComplexF32;    ## no critic (Modules::ProhibitMultiplePackages) -- Internal records share the loader file.
        FFI::Platypus::Record::record_layout_1( float => 're', float => 'im' );
    }
    return 1;
}

my $platypus;

sub library_path {
    my @dirs = File::Spec->splitdir( abs_path(__FILE__) );
    splice @dirs, -6;
    my $ext     = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default = File::Spec->catfile( @dirs, 'target', 'release', "libricemath_conv_capi.$ext" );
    my $env     = $ENV{RICEMATH_CONV_LIB};
    my $path    = defined $env && length $env ? $env : $default;
    return $path if -f $path;
    return Math::RiceMath::Conv::Error::LibraryNotFound->throw(
              message => 'C library not found: RICEMATH_CONV_LIB='
            . ( $env // '(unset)' )
            . "; default path $default" );
}

sub function {
    my ( $c_name, $types ) = @_;
    if ( !$platypus ) {
        require FFI::Platypus;
        FFI::Platypus->VERSION('2.00');
        _define_records();
        $platypus = FFI::Platypus->new( api => 2, lib => library_path() );
        $platypus->type( 'record(Math::RiceMath::Conv::FFI::Detail)*' => 'detail_t' );
    }
    return $platypus->function( $c_name => $types => 'sint32' );
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv::FFI - Internal FFI::Platypus loader of Math::RiceMath::Conv

=head1 DESCRIPTION

Internal module. It loads the C library from C<RICEMATH_CONV_LIB>, else from
C<target/release/libricemath_conv_capi.so> (C<.dylib> on macOS) under the
repository root, and defines the record types of the C header. A missing file
throws C<Math::RiceMath::Conv::Error::LibraryNotFound>.

=head1 FUNCTIONS

C<library_path> returns the path of the C library or throws. C<function> takes a
C name and argument types and returns a function object.

=cut
