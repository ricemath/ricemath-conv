package Math::RiceMath::Conv;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Conv - Convolution and correlation through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Conv ();

=head1 DESCRIPTION

This distribution provides the foundation for a Perl binding to the RiceMath
convolution C library using FFI::Platypus 2.x. This initial module exports no
functions. The caller supplies the compiled C library.

=head1 LICENSE

MIT OR Apache-2.0. You may use this distribution under either license.

=cut
