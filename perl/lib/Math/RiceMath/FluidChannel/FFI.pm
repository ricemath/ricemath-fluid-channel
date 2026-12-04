package Math::RiceMath::FluidChannel::FFI;
use 5.020;
use strict;
use warnings;
use Carp                                qw(croak);
use File::Basename                      qw(dirname);
use File::Spec                          ();
use Math::RiceMath::FluidChannel::Error ();
my $ffi;
my %native;
END { %native = (); undef $ffi; }

sub library_path {
    my $root = __FILE__;
    $root = dirname($root) for 1 .. 6;
    my $ext      = $^O eq 'darwin' ? 'dylib' : 'so';
    my $default  = File::Spec->rel2abs("$root/target/release/libricemath_fluid_channel_capi.$ext");
    my $override = $ENV{RICEMATH_FLUID_CHANNEL_LIB};
    my $path     = $override // $default;
    return $path if -f $path;
    return Math::RiceMath::FluidChannel::Error::LibraryNotFound->throw(
              message => 'Library not found: RICEMATH_FLUID_CHANNEL_LIB='
            . ( $override // '(unset)' )
            . "; default=$default" );
}

sub instance {
    return $ffi if $ffi;
    my $path = library_path();
    require FFI::Platypus;
    require FFI::Platypus::Record;
    for my $class (qw(Section64 Section32 Culvert64 Culvert32 Detail)) {
        ( __PACKAGE__ . "::$class" )->_layout();
    }
    my $loaded = FFI::Platypus->new( api => 2 );
    $loaded->lib($path);
    $ffi = $loaded;
    return $ffi;
}

sub make_function {
    my ( $cname, $names, $suffix ) = @_;
    return sub {
        my @args = @_;
        croak "$cname expects " . scalar @{$names} . " arguments" if @args != @{$names};
        croak "$cname expects an input hash reference"            if ref $args[0] ne "HASH";
        my $api    = instance();
        my $single = $suffix eq '_f32';
        my $scalar = $single                  ? 'float'   : 'double';
        my $shape  = $names->[0] eq 'culvert' ? 'Culvert' : 'Section';
        my $class  = __PACKAGE__ . '::' . $shape . ( $single ? '32' : '64' );
        $native{$cname} //= $api->function(
            $cname,
            [   "record($class)*", ( ($scalar) x ( @{$names} - 1 ) ),
                "$scalar*", 'record(Math::RiceMath::FluidChannel::FFI::Detail)*'
            ],
            'sint32'
        );
        my $input = $class->new;
        my $hash  = shift @args;
        my @fields
            = $shape eq 'Section'
            ? qw(width bottom_width side_slope diameter kind)
            : qw(diameter span rise length n entrance_loss barrel);
        for my $field (@fields) { $input->$field( $hash->{$field} // 0 ) }
        my $detail = Math::RiceMath::FluidChannel::FFI::Detail->new;
        my $out    = 0;
        my $status = $native{$cname}->call( $input, @args, \$out, $detail );
        Math::RiceMath::FluidChannel::Error->from_detail($detail) if $status;
        return $out;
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

=head1 DESCRIPTION

Loads RICEMATH_FLUID_CHANNEL_LIB when set, otherwise the repository release
library (.so or .dylib). Input hashes use the fields and numeric selectors in
the C header; omitted inactive fields are zero. Each call owns its records.

=cut
