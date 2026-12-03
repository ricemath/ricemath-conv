package Math::RiceMath::Conv::Error;

use 5.020;
use strict;
use warnings;
use Symbol qw(qualify_to_ref);
use overload
    q{""}    => \&message,
    fallback => 1;

our $VERSION = '0.1.0';

my @KIND_NAMES = qw(ok invalid_input no_value null_pointer panic unknown_error);
my @KIND_CLASSES = (
    undef, qw(InvalidInput NoValue NullPointer Panic UnknownError),
);
my @FIELDS = qw(
    status kind kind_name field reason position
    expected found index expected_value found_value
);

sub throw {
    my ( $class, %args ) = @_;
    my $kind = $args{kind};
    if ( $class eq __PACKAGE__ && defined $kind && $KIND_CLASSES[$kind] ) {
        $class = __PACKAGE__ . q{::} . $KIND_CLASSES[$kind];
    }
    if ( defined $kind && !defined $args{kind_name} ) {
        $args{kind_name} = $KIND_NAMES[$kind] // 'unknown_error';
    }
    die bless {%args}, $class;
}

for my $name (@FIELDS) {
    my $code = sub {
        my ($self) = @_;
        return $self->{$name};
    };
    my $glob = qualify_to_ref( $name, __PACKAGE__ );
    *{$glob} = $code;
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $text = $self->{kind_name} // 'error';
    for my $part ( $self->{field}, $self->{reason} ) {
        $text .= ": $part" if defined $part && length $part;
    }
    return $text . ' (status ' . ( $self->{status} // 0 ) . ')';
}

{

    package Math::RiceMath::Conv::Error::InvalidInput;
    use parent -norequire, 'Math::RiceMath::Conv::Error';
}

{

    package Math::RiceMath::Conv::Error::NoValue;
    use parent -norequire, 'Math::RiceMath::Conv::Error';
}

{

    package Math::RiceMath::Conv::Error::NullPointer;
    use parent -norequire, 'Math::RiceMath::Conv::Error';
}

{

    package Math::RiceMath::Conv::Error::Panic;
    use parent -norequire, 'Math::RiceMath::Conv::Error';
}

{

    package Math::RiceMath::Conv::Error::UnknownError;
    use parent -norequire, 'Math::RiceMath::Conv::Error';
}

{

    package Math::RiceMath::Conv::Error::LibraryNotFound;
    use parent -norequire, 'Math::RiceMath::Conv::Error';
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv::Error - Exception classes of Math::RiceMath::Conv

=head1 SYNOPSIS

    use Math::RiceMath::Conv::Error ();
    Math::RiceMath::Conv::Error->throw( kind => 1, status => 1 );

=head1 DESCRIPTION

Each C error kind has one subclass: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> and C<UnknownError>. C<LibraryNotFound> reports a missing C library.
An object stringifies to its message.

=head1 METHODS

=head2 throw

Class method. Takes a list of field names and values and dies with an object. On
the base class, the C<kind> field selects the subclass.

=head2 status

The code that the C function returned.

=head2 kind

The low byte of the code.

=head2 kind_name

The name of the kind, for example C<invalid_input>.

=head2 field

The name of the faulty argument, from the C detail.

=head2 reason

The reason text from the C detail.

=head2 position

The zero-based index of the faulty argument, or undef.

=head2 expected

=head2 found

=head2 index

=head2 expected_value

=head2 found_value

The number fields that the C detail marks as set. They are undef when not set.

=head2 message

The text of the error. The object stringifies to it.

=cut
