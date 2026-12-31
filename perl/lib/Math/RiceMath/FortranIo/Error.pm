package Math::RiceMath::FortranIo::Error;

use strict;
use warnings;

our $VERSION = 'v0.1.0';

use overload
    '""'     => \&message,
    'bool'   => sub { 1 },
    fallback => 1;

sub new {
    my ( $class, %field ) = @_;
    return bless {
        kind     => $field{kind},
        name     => $field{name},
        reason   => $field{reason},
        position => $field{position} || 0,
    }, $class;
}

sub kind     { return $_[0]{kind} }
sub name     { return $_[0]{name} }
sub reason   { return $_[0]{reason} }
sub position { return $_[0]{position} }

sub message {
    my ($self) = @_;
    return "$self->{kind}: argument '$self->{name}': $self->{reason}";
}

sub throw {
    my ( $class, %field ) = @_;
    die $class->new(%field);
}

1;

__END__

=encoding utf8

=head1 NAME

Math::RiceMath::FortranIo::Error - the error of a Math::RiceMath::FortranIo function

=head1 SYNOPSIS

    use Math::RiceMath::FortranIo qw(parse_real_free);
    my $x = eval { parse_real_free('abc') };
    if ( ref $@ ) {
        print $@->kind, ' ', $@->name, ' ', $@->reason, "\n";
    }

=head1 DESCRIPTION

A function that gets input that the library rejects dies with an object of this class.
The object prints as one line: C<kind: argument 'name': reason>.

=head1 METHODS

=head2 kind

The kind of the error: C<invalid-input>, C<length>, C<overflow>, C<null-pointer> or C<internal>.

=head2 name

The name of the argument that caused the error, for example C<text>, C<w> or C<values>.

=head2 reason

A short sentence that says what is wrong.

=head2 position

The byte offset in the input text where the error was found. It is 0 when there is no place.

=head2 message

The one-line text of the error. It is also the text of the object when it is printed.

=head2 new

Makes an error object from C<kind>, C<name>, C<reason> and C<position>.

=head2 throw

Makes an error object and dies with it.

=cut
