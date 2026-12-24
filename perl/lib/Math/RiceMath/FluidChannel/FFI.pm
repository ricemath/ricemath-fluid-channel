package Math::RiceMath::FluidChannel::FFI;
use 5.020;
use strict;
use warnings;
use Carp                                qw(carp croak);
use Scalar::Util                        qw(blessed looks_like_number);
use FFI::Platypus                       ();
use FFI::Platypus::Record               ();
use Math::RiceMath::FluidChannel::Error ();
my $ffi;
my $seen;    # Set when a numeric slot holds a reference: the measured path takes over.
END { undef $ffi }

sub library_path {
    require Math::RiceMath::FluidChannel;
    return Math::RiceMath::FluidChannel::library_path();
}

sub instance {
    return $ffi if $ffi;
    my $path = library_path();
    for my $class (qw(Section64 Section32 Culvert64 Culvert32 Reach64 Reach32 Detail)) {
        ( __PACKAGE__ . "::$class" )->_layout();
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub record_arg {
    my ( $shape, $single, $hash ) = @_;
    croak "$shape expects a hash reference" if ref $hash ne 'HASH';
    my %fields = (
        Section => [qw(width bottom_width side_slope diameter kind)],
        Culvert => [qw(diameter span rise length n entrance_loss barrel)],
        Reach   => [qw(discharge n slope k g)],
    );
    my $class = __PACKAGE__ . "::$shape" . ( $single ? '32' : '64' );
    my $input = $class->new;
    for my $field ( @{ $fields{$shape} } ) {
        my $item = $hash->{$field} // 0;
        if ( ref $item ) { $seen = 1; $item = 0 }
        $input->$field($item);
    }
    return ( "record($class)*", $input );
}

sub call_args {
    my ( $names, $single, $args ) = @_;
    my $scalar = $single ? 'float' : 'double';
    my ( @types, @values );
    for my $name ( @{$names} ) {
        my $value = shift @{$args};
        if ( $name eq 'section' || $name eq 'culvert' || $name eq 'reach' ) {
            my ( $type, $input ) = record_arg( ucfirst($name), $single, $value );
            push @types,  $type;
            push @values, $input;
        }
        elsif ( $name eq 'steps' ) {
            croak 'steps must be an unsigned 32-bit integer'
                if !defined $value
                || ref $value
                || $value !~ /\A[0-9]+\z/xms
                || $value > 4_294_967_295;
            push @types,  'uint32';
            push @values, $value;
        }
        elsif ( $name eq 'depths' || $name eq 'stations' ) {
            croak "$name expects an array reference" if ref $value ne 'ARRAY';
            if ( $name eq 'stations' ) {
                push @types,  "$scalar\[\]", 'size_t';
                push @values, $value,        scalar @{$value};
            }
            else {
                push @types,  'size_t',         "$scalar\[\]";
                push @values, scalar @{$value}, $value;
            }
        }
        else { $seen = 1 if ref $value; push @types, $scalar; push @values, $value }
    }
    return ( \@types, \@values );
}

sub make_function {
    my ( $cname, $names, $suffix ) = @_;
    return sub {
        my @args = @_;
        croak "$cname expects " . scalar @{$names} . " arguments" if @args != @{$names};
        my $api    = instance();
        my $single = $suffix eq '_f32';
        my @names  = @{$names};
        if ( $cname =~ /_(?:standard_step_depth|direct_step_length)(?:_f32)?\z/xms ) {
            my %reach;
            @reach{qw(discharge n slope k g)} = splice @args, 1, 5;
            splice @names, 1, 5, 'reach';
            splice @args,  1, 0, \%reach;
        }
        if ( $cname =~ /_direct_step_length(?:_f32)?\z/xms ) {
            my $pair = splice @args, -2, 1;
            croak 'depths must have two elements' if ref $pair ne 'ARRAY' || @{$pair} != 2;
            splice @args, -1, 0, @{$pair};
            splice @names, -2, 1, 'depth_start', 'depth_end';
        }
        my @plain = @args;
        $seen = 0;
        my ( $types, $values ) = call_args( \@names, $single, \@args );
        return measured_call( $cname, \@names, $single, \@plain ) if $seen;
        my $detail  = Math::RiceMath::FluidChannel::FFI::Detail->new;
        my $out     = 0;
        my $profile = $cname =~ /_standard_step_profile(?:_f32)?\z/xms;
        my $class   = $cname =~ /_profile_class(?:_f32)?\z/xms;

        if ( !$profile ) {
            push @{$types}, ( $class ? 'sint32*' : $single ? 'float*' : 'double*' );
            push @{$values}, \$out;
        }
        push @{$types}, 'record(Math::RiceMath::FluidChannel::FFI::Detail)*';
        my $native = $api->function( $cname, $types, 'sint32' );
        my $status = $native->call( @{$values}, $detail );
        Math::RiceMath::FluidChannel::Error->from_detail($detail) if $status;

        # Keep Perl's zero-based profile numbers while C uses codes 1 through 12.
        return $profile ? 1 : $class ? $out - 1 : $out;
    };
}

# The measured path: it runs only after a numeric slot held a reference.
my %slot_fields = (
    section => [qw(width bottom_width side_slope diameter kind)],
    culvert => [qw(diameter span rise length n entrance_loss barrel)],
    reach   => [qw(discharge n slope k g)],
);
my @section_slots
    = ( [ 'width', q{} ], [ 'bottom_width', 'side_slope' ], [ 'side_slope', q{} ], ['diameter'] );

sub measured_error {
    my ( $kind, $field, $reason ) = @_;
    my @names = qw(ok invalid_input out_of_range no_value);
    return Math::RiceMath::FluidChannel::Error->throw(
        status    => $kind,
        kind      => $kind,
        kind_name => $names[$kind],
        field     => $field,
        reason    => $reason,
        position  => undef,
        message   => "$names[$kind]: $field: $reason",
        map { $_ => undef } qw(expected found index expected_value found_value),
    );
}

# Return the nominal value and the deviation of one input (a number or a { value, std_dev } record).
sub measure {
    my ( $input, $item ) = @_;
    return ( $item, 0 ) if defined $item && !ref $item && looks_like_number($item);
    if ( blessed($item)
        || ( ref $item eq 'HASH' && ( exists $item->{nominal} || exists $item->{correlation} ) ) )
    {
        measured_error( 1, $input,
            'RiceMath Uncertain objects are not accepted: the call would lose their correlations; '
                . 'pass { value => ..., std_dev => ... } records and use the gradient for correlated variance'
        );
    }
    croak "$input expects a number or a { value, std_dev } record"
        if ref $item ne 'HASH' || !defined $item->{value} || !looks_like_number( $item->{value} );
    my $sd = $item->{std_dev};
    measured_error( 1, 'std_dev', "of $input is negative, infinite or NaN" )
        if !defined $sd || !looks_like_number($sd) || !( $sd >= 0 && $sd < 9**9**9 );
    return ( $item->{value}, $sd );
}

my $f32_tail = qr/(?:_f32)?\z/xms;
my @no_measure
    = map {qr/_$_$f32_tail/xms} qw(direct_step_length profile_class standard_step_profile);

# Collect the native values and deviations of one record slot (section, culvert or reach).
sub record_slot {
    my ( $name, $item, $single ) = @_;
    croak "$name expects a hash reference" if ref $item ne 'HASH';
    my ( %nominal, %sd );
    for my $field ( @{ $slot_fields{$name} } ) {
        my $tag = ( $name eq 'section' && $field eq 'kind' )
            || ( $name eq 'culvert' && $field eq 'barrel' );
        croak "$field must be a plain number" if $tag && ref( $item->{$field} );
        ( $nominal{$field}, $sd{$field} ) = measure( $field, $item->{$field} // 0 );
    }
    my @active
        = $name eq 'reach'   ? @{ $slot_fields{reach} }
        : $name eq 'section' ? @{ $section_slots[ $nominal{kind} ] // [ q{}, q{} ] }
        : (
        ( $nominal{barrel} == 1 ? qw(span rise) : ( 'diameter', q{} ) ),
        qw(length n entrance_loss)
        );
    push @active, q{} if $name eq 'section' && @active < 2;
    my $class = __PACKAGE__ . q{::} . ucfirst($name) . ( $single ? '32' : '64' );
    my $input = $class->new;
    $input->$_( $nominal{$_} ) for @{ $slot_fields{$name} };
    return ( "record($class)*", $input, [ map { $_ eq q{} ? 0 : $sd{$_} } @active ], \@active );
}

sub collect_measured {
    my ( $names, $args, $single ) = @_;
    my $scalar = $single ? 'float' : 'double';
    my ( @types, @values, @devs, @slots );
    for my $i ( 0 .. $#{$names} ) {
        my ( $name, $item ) = ( $names->[$i], $args->[$i] );
        if ( $slot_fields{$name} ) {
            my ( $type, $input, $sds, $active ) = record_slot( $name, $item, $single );
            push @types,  $type;
            push @values, $input;
            push @devs,   @{$sds};
            push @slots,  @{$active};
            next;
        }
        my ( $value, $sd ) = measure( $name, $item );
        push @types,  $scalar;
        push @values, $value;
        push @devs,   $sd;
        push @slots,  $name;
    }
    return ( \@types, \@values, \@devs, \@slots );
}

sub measured_call {
    my ( $cname, $names, $single, $args ) = @_;
    croak "$cname does not accept measured inputs" if grep { $cname =~ $_ } @no_measure;
    my $fmt = $single ? 'f' : 'd';
    my ( $types, $values, $devs, $slots ) = collect_measured( $names, $args, $single );
    my @types  = @{$types};
    my @values = @{$values};
    my @devs   = @{$devs};
    my @slots  = @{$slots};
    my $count  = @devs;
    my $sdbuf  = pack( "$fmt*", @devs );
    my $vbuf   = pack( $fmt,    0 );
    my $ebuf   = pack( $fmt,    0 );
    my $nbuf   = pack( 'l',     0 );
    my $gbuf   = pack( "$fmt*", (0) x $count );
    require FFI::Platypus::Buffer;
    my $pointer = \&FFI::Platypus::Buffer::scalar_to_pointer;
    my $detail  = Math::RiceMath::FluidChannel::FFI::Detail->new;
    push @types, ('opaque') x 6, 'record(Math::RiceMath::FluidChannel::FFI::Detail)*';
    push @values, $pointer->($sdbuf), undef,
        ( map { $pointer->($_) } ( $vbuf, $ebuf, $nbuf, $gbuf ) ), $detail;

# The six pointers are in C order: std_dev, corr (NULL: independent), out_value, out_std_dev, out_note, out_grad.
    ( my $native_name = $cname ) =~ s{(_f32)?\z}{'_propagate' . ( $1 // q{} )}exms;
    my $native = instance()->function( $native_name, \@types, 'sint32' );
    my $status = $native->call(@values);
    Math::RiceMath::FluidChannel::Error->from_detail($detail) if $status;
    my $note = unpack( 'l', $nbuf );
    my ( $kind, $position ) = ( $note % 256, int( $note / 256 ) );
    my $input = $position ? $slots[ $position - 1 ] // q{} : q{};
    measured_error( 3, $cname,
        'no value within two standard deviations of a seam'
            . ( length $input ? " (input $input)" : q{} ) )
        if $kind == 2;
    my @warnings = $kind == 1 ? ( { kind => 'near_limit', input => $input } ) : ();
    carp "near_limit: $input" if @warnings;
    return {
        value    => unpack( $fmt, $vbuf ),
        std_dev  => unpack( $fmt, $ebuf ),
        gradient => [ unpack( "$fmt*", $gbuf ) ],
        inputs   => \@slots,
        warnings => \@warnings,
    };
}

package Math::RiceMath::FluidChannel::FFI::Section64;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep C records with their loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(double width double bottom_width double side_slope double diameter sint32 kind));
}

package Math::RiceMath::FluidChannel::FFI::Section32;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep C records with their loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(float width float bottom_width float side_slope float diameter sint32 kind));
}

package Math::RiceMath::FluidChannel::FFI::Culvert64;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep C records with their loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(double diameter double span double rise double length double n double entrance_loss sint32 barrel)
    );
}

package Math::RiceMath::FluidChannel::FFI::Culvert32;    ## no critic (Modules::ProhibitMultiplePackages) -- Keep C records with their loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(float diameter float span float rise float length float n float entrance_loss sint32 barrel)
    );
}

package Math::RiceMath::FluidChannel::FFI::Reach64;      ## no critic (Modules::ProhibitMultiplePackages) -- Keep C records with their loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(double discharge double n double slope double k double g));
}

package Math::RiceMath::FluidChannel::FFI::Reach32;      ## no critic (Modules::ProhibitMultiplePackages) -- Keep C records with their loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(float discharge float n float slope float k float g));
}

package Math::RiceMath::FluidChannel::FFI::Detail;       ## no critic (Modules::ProhibitMultiplePackages) -- Keep the detail layout with its loader.

sub _layout {
    return FFI::Platypus::Record::record_layout_1(
        qw(sint32 code uint32 set uint64 expected uint64 found uint64 index double expected_value double found_value string(32) field string(128) reason)
    );
}
1;
__END__
=head1 NAME

Math::RiceMath::FluidChannel::FFI - Internal Platypus loader and C records

=cut
