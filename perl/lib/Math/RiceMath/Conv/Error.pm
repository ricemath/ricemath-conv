package Math::RiceMath::Conv::Error;

use 5.020;
use strict;
use warnings;
use Symbol qw(qualify_to_ref);
use overload q{""} => \&message, fallback => 1;

our $VERSION = '0.1.0';

my @KINDS = qw(ok invalid_input no_value null_pointer panic unknown_error);
my @CLASS = ( undef, qw(InvalidInput NoValue NullPointer Panic UnknownError) );
my @FIELDS =
    qw(status kind kind_name field reason position expected found index expected_value found_value);

for my $name (@FIELDS) {
    *{ qualify_to_ref( $name, __PACKAGE__ ) } = sub { $_[0]{$name} };
}

for my $sub ( grep {defined} @CLASS, 'LibraryNotFound' ) {
    @{ __PACKAGE__ . "::${sub}::ISA" } = (__PACKAGE__);
}

sub throw {
    my ( $class, %arg ) = @_;
    my $kind = $arg{kind};
    $class .= "::$CLASS[$kind]" if $class eq __PACKAGE__ && defined $kind && $CLASS[$kind];
    $arg{kind_name} //= $KINDS[$kind] // 'unknown_error' if defined $kind;
    die bless {%arg}, $class;
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $text = join ': ', grep { defined && length } $self->{kind_name} // 'error',
        $self->{field}, $self->{reason};
    return "$text (status " . ( $self->{status} // 0 ) . ')';
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv::Error - Exception classes of Math::RiceMath::Conv

=head1 DESCRIPTION

Each C error kind has one subclass: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> and C<UnknownError>. C<LibraryNotFound> reports a missing C library.
An object stringifies to its message. The number fields are undef when the C
detail does not set them.

=head1 METHODS

=head2 throw

Class method. Takes field names and values and dies with an object. On the base
class, the C<kind> field selects the subclass.

=head2 message

The text of the error. The object stringifies to it.

=head2 status

The C code.

=head2 kind

The low byte of the code.

=head2 kind_name

The name of the kind.

=head2 field

The faulty argument name, from the C detail.

=head2 reason

The reason text from the C detail.

=head2 position

The zero-based argument index, or undef.

=head2 expected

=head2 found

=head2 index

=head2 expected_value

=head2 found_value

Number fields of the C detail.

=cut
