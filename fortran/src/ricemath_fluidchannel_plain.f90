!> Fortran binding of the C library of this repository (capi/).
!> Every function of capi/include/ricemath_fluidchannel.h (double precision) is bound by name:
!> the C name rm_fluidchannel_<name> is fc_<name> here. Each function returns a status code.
!> 0 is success. A non-zero code is an error: the process does not stop. The optional last
!> argument "detail" receives the field name and the reason of an error.
module ricemath_fluidchannel_plain
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: FC_OK = 0, FC_INVALID_INPUT = 1, FC_OUT_OF_RANGE = 2, &
                                           FC_NO_VALUE = 3, FC_NO_CONVERGENCE = 4, FC_NULL_POINTER = 5, &
                                           FC_PANIC = 6, FC_UNKNOWN_ERROR = 7
  integer(c_int32_t), parameter, public :: FC_SECTION_RECTANGULAR = 0, FC_SECTION_TRAPEZOIDAL = 1, &
                                           FC_SECTION_TRIANGULAR = 2, FC_SECTION_CIRCULAR = 3
  integer(c_int32_t), parameter, public :: FC_BARREL_CIRCULAR = 0, FC_BARREL_BOX = 1

  !> A channel section. Use fc_rectangle, fc_trapezoid, fc_triangle or fc_circle to fill it.
  type, bind(c), public :: fc_section
    real(c_double) :: width = 0.0_c_double
    real(c_double) :: bottom_width = 0.0_c_double
    real(c_double) :: side_slope = 0.0_c_double
    real(c_double) :: diameter = 0.0_c_double
    integer(c_int32_t) :: kind = FC_SECTION_RECTANGULAR
  end type fc_section

  !> A reach: discharge, Manning n, bed slope, unit factor k and gravity g.
  type, bind(c), public :: fc_reach
    real(c_double) :: discharge = 0.0_c_double
    real(c_double) :: n = 0.0_c_double
    real(c_double) :: slope = 0.0_c_double
    real(c_double) :: k = 1.0_c_double
    real(c_double) :: g = 9.80665_c_double
  end type fc_reach

  !> A culvert. barrel is FC_BARREL_CIRCULAR (diameter) or FC_BARREL_BOX (span, rise).
  type, bind(c), public :: fc_culvert
    real(c_double) :: diameter = 0.0_c_double
    real(c_double) :: span = 0.0_c_double
    real(c_double) :: rise = 0.0_c_double
    real(c_double) :: length = 0.0_c_double
    real(c_double) :: n = 0.0_c_double
    real(c_double) :: entrance_loss = 0.0_c_double
    integer(c_int32_t) :: barrel = FC_BARREL_CIRCULAR
  end type fc_culvert

  !> Detail of an error: the code, the name of the input at fault and the reason (C strings).
  type, bind(c), public :: fc_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0.0_c_double
    real(c_double) :: found_value = 0.0_c_double
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type fc_error_detail

  public :: fc_rectangle, fc_trapezoid, fc_triangle, fc_circle
  public :: fc_circular_barrel, fc_box_barrel
  public :: fc_error_kind, fc_error_kind_name, fc_version, fc_detail_field, fc_detail_reason

  interface
    function c_error_kind(code) result(kind) bind(c, name="rm_fluidchannel_error_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) result(p) bind(c, name="rm_fluidchannel_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function c_error_kind_name
    function c_version() result(p) bind(c, name="rm_fluidchannel_version")
      import :: c_ptr
      type(c_ptr) :: p
    end function c_version
    function c_strlen(p) result(n) bind(c, name="strlen")
      import :: c_ptr, c_size_t
      type(c_ptr), value :: p
      integer(c_size_t) :: n
    end function c_strlen
  end interface

  public :: fc_manning_discharge, &
    fc_chezy_discharge, &
    fc_critical_slope, &
    fc_normal_depth, &
    fc_chezy_normal_depth, &
    fc_friction_slope, &
    fc_gvf_slope, &
    fc_standard_step_depth, &
    fc_direct_step_length, &
    fc_culvert_full_flow_loss, &
    fc_culvert_outlet_control_headwater, &
    fc_flow_area, &
    fc_wetted_perimeter, &
    fc_top_width, &
    fc_hydraulic_radius, &
    fc_centroid_depth, &
    fc_froude_number, &
    fc_critical_depth, &
    fc_specific_energy, &
    fc_alternate_depth, &
    fc_specific_force, &
    fc_sequent_depth, &
    fc_jump_head_loss, &
    fc_rectangular_weir_discharge, &
    fc_v_notch_weir_discharge, &
    fc_broad_crested_weir_discharge, &
    fc_rectangular_weir_head, &
    fc_culvert_full_flow_discharge, &
    fc_parabola_area, &
    fc_parabola_wetted_perimeter, &
    fc_parabola_top_width, &
    fc_parabola_hydraulic_radius, &
    fc_compound_flow_area, &
    fc_compound_wetted_perimeter, &
    fc_compound_top_width, &
    fc_compound_hydraulic_radius, &
    fc_compound_conveyance_dcm, &
    fc_compound_conveyance_scm, &
    fc_shields_parameter, &
    fc_critical_shear_stress, &
    fc_bedload_mpm, &
    fc_bedload_eb, &
    fc_culvert_outlet_control_discharge, &
    fc_minimum_specific_energy, &
    fc_energy_discharge, &
    fc_max_discharge_at_energy, &
    fc_profile_class, &
    fc_standard_step_profile, &
    fc_manning_roughness, &
    fc_chezy_coefficient, &
    fc_mean_boundary_shear_stress, &
    fc_trapezoidal_weir_discharge, &
    fc_trapezoidal_weir_head, &
    fc_v_notch_weir_head

  interface
    function fc_manning_discharge(section, depth, n, slope, k, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_manning_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: n
      real(c_double), value :: slope
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_manning_discharge
    function fc_chezy_discharge(section, depth, c, slope, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_chezy_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: c
      real(c_double), value :: slope
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_chezy_discharge
    function fc_critical_slope(section, discharge, n, k, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_critical_slope")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: discharge
      real(c_double), value :: n
      real(c_double), value :: k
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_critical_slope
    function fc_normal_depth(section, discharge, n, slope, k, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_normal_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: discharge
      real(c_double), value :: n
      real(c_double), value :: slope
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_normal_depth
    function fc_chezy_normal_depth(section, discharge, c, slope, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_chezy_normal_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: discharge
      real(c_double), value :: c
      real(c_double), value :: slope
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_chezy_normal_depth
    function fc_friction_slope(section, depth, discharge, n, k, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_friction_slope")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: n
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_friction_slope
    function fc_gvf_slope(section, depth, discharge, n, slope, k, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_gvf_slope")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: n
      real(c_double), value :: slope
      real(c_double), value :: k
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_gvf_slope
    function fc_standard_step_depth(section, reach, depth, dx, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_standard_step_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      type(fc_reach), intent(in) :: reach
      real(c_double), value :: depth
      real(c_double), value :: dx
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_standard_step_depth
    function fc_direct_step_length(section, reach, depth_start, depth_end, steps, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_direct_step_length")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      type(fc_reach), intent(in) :: reach
      real(c_double), value :: depth_start
      real(c_double), value :: depth_end
      integer(c_int32_t), value :: steps
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_direct_step_length
    function fc_culvert_full_flow_loss(culvert, discharge, k, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_culvert_full_flow_loss")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_culvert), intent(in) :: culvert
      real(c_double), value :: discharge
      real(c_double), value :: k
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_culvert_full_flow_loss
    function fc_culvert_outlet_control_headwater(culvert, discharge, k, g, outlet_depth, slope, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_culvert_outlet_control_headwater")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_culvert), intent(in) :: culvert
      real(c_double), value :: discharge
      real(c_double), value :: k
      real(c_double), value :: g
      real(c_double), value :: outlet_depth
      real(c_double), value :: slope
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_culvert_outlet_control_headwater
    function fc_flow_area(section, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_flow_area")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_flow_area
    function fc_wetted_perimeter(section, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_wetted_perimeter")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_wetted_perimeter
    function fc_top_width(section, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_top_width")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_top_width
    function fc_hydraulic_radius(section, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_hydraulic_radius")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_hydraulic_radius
    function fc_centroid_depth(section, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_centroid_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_centroid_depth
    function fc_froude_number(section, depth, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_froude_number")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_froude_number
    function fc_critical_depth(section, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_critical_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_critical_depth
    function fc_specific_energy(section, depth, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_specific_energy")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_specific_energy
    function fc_alternate_depth(section, depth, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_alternate_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_alternate_depth
    function fc_specific_force(section, depth, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_specific_force")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_specific_force
    function fc_sequent_depth(section, depth, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_sequent_depth")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_sequent_depth
    function fc_jump_head_loss(section, depth, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_jump_head_loss")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_jump_head_loss
    function fc_rectangular_weir_discharge(width, head, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_rectangular_weir_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: width
      real(c_double), value :: head
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_rectangular_weir_discharge
    function fc_v_notch_weir_discharge(angle, head, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_v_notch_weir_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: angle
      real(c_double), value :: head
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_v_notch_weir_discharge
    function fc_broad_crested_weir_discharge(width, head, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_broad_crested_weir_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: width
      real(c_double), value :: head
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_broad_crested_weir_discharge
    function fc_rectangular_weir_head(width, discharge, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_rectangular_weir_head")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: width
      real(c_double), value :: discharge
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_rectangular_weir_head
    function fc_culvert_full_flow_discharge(culvert, loss, k, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_culvert_full_flow_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_culvert), intent(in) :: culvert
      real(c_double), value :: loss
      real(c_double), value :: k
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_culvert_full_flow_discharge
    function fc_parabola_area(c, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_parabola_area")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: c
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_parabola_area
    function fc_parabola_wetted_perimeter(c, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_parabola_wetted_perimeter")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: c
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_parabola_wetted_perimeter
    function fc_parabola_top_width(c, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_parabola_top_width")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: c
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_parabola_top_width
    function fc_parabola_hydraulic_radius(c, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_parabola_hydraulic_radius")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: c
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_parabola_hydraulic_radius
    function fc_compound_flow_area(bottom_width, side_slope, bank_height, left_width, right_width, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_compound_flow_area")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: bottom_width
      real(c_double), value :: side_slope
      real(c_double), value :: bank_height
      real(c_double), value :: left_width
      real(c_double), value :: right_width
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_compound_flow_area
    function fc_compound_wetted_perimeter(bottom_width, side_slope, bank_height, left_width, right_width, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_compound_wetted_perimeter")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: bottom_width
      real(c_double), value :: side_slope
      real(c_double), value :: bank_height
      real(c_double), value :: left_width
      real(c_double), value :: right_width
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_compound_wetted_perimeter
    function fc_compound_top_width(bottom_width, side_slope, bank_height, left_width, right_width, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_compound_top_width")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: bottom_width
      real(c_double), value :: side_slope
      real(c_double), value :: bank_height
      real(c_double), value :: left_width
      real(c_double), value :: right_width
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_compound_top_width
    function fc_compound_hydraulic_radius(bottom_width, side_slope, bank_height, left_width, right_width, depth, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_compound_hydraulic_radius")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: bottom_width
      real(c_double), value :: side_slope
      real(c_double), value :: bank_height
      real(c_double), value :: left_width
      real(c_double), value :: right_width
      real(c_double), value :: depth
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_compound_hydraulic_radius
    function fc_compound_conveyance_dcm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_compound_conveyance_dcm")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: bottom_width
      real(c_double), value :: side_slope
      real(c_double), value :: bank_height
      real(c_double), value :: left_width
      real(c_double), value :: right_width
      real(c_double), value :: depth
      real(c_double), value :: n_main
      real(c_double), value :: n_plain
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_compound_conveyance_dcm
    function fc_compound_conveyance_scm(bottom_width, side_slope, bank_height, left_width, right_width, depth, n_main, n_plain, k, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_compound_conveyance_scm")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: bottom_width
      real(c_double), value :: side_slope
      real(c_double), value :: bank_height
      real(c_double), value :: left_width
      real(c_double), value :: right_width
      real(c_double), value :: depth
      real(c_double), value :: n_main
      real(c_double), value :: n_plain
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_compound_conveyance_scm
    function fc_shields_parameter(shear_stress, sediment_density, water_density, grain_diameter, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_shields_parameter")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: shear_stress
      real(c_double), value :: sediment_density
      real(c_double), value :: water_density
      real(c_double), value :: grain_diameter
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_shields_parameter
    function fc_critical_shear_stress(critical_shields, sediment_density, water_density, grain_diameter, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_critical_shear_stress")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: critical_shields
      real(c_double), value :: sediment_density
      real(c_double), value :: water_density
      real(c_double), value :: grain_diameter
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_critical_shear_stress
    function fc_bedload_mpm(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_bedload_mpm")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: shear_stress
      real(c_double), value :: critical_shields
      real(c_double), value :: sediment_density
      real(c_double), value :: water_density
      real(c_double), value :: grain_diameter
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_bedload_mpm
    function fc_bedload_eb(shear_stress, critical_shields, sediment_density, water_density, grain_diameter, g, viscosity, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_bedload_eb")
      import :: c_int32_t, c_double, fc_error_detail
      real(c_double), value :: shear_stress
      real(c_double), value :: critical_shields
      real(c_double), value :: sediment_density
      real(c_double), value :: water_density
      real(c_double), value :: grain_diameter
      real(c_double), value :: g
      real(c_double), value :: viscosity
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_bedload_eb
    function fc_culvert_outlet_control_discharge(culvert, headwater, k, g, outlet_depth, slope, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_culvert_outlet_control_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_culvert), intent(in) :: culvert
      real(c_double), value :: headwater
      real(c_double), value :: k
      real(c_double), value :: g
      real(c_double), value :: outlet_depth
      real(c_double), value :: slope
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_culvert_outlet_control_discharge
    function fc_minimum_specific_energy(section, discharge, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_minimum_specific_energy")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: discharge
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_minimum_specific_energy
    function fc_energy_discharge(section, depth, energy, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_energy_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: energy
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_energy_discharge
    function fc_max_discharge_at_energy(section, energy, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_max_discharge_at_energy")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: energy
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_max_discharge_at_energy
    function fc_profile_class(section, depth, discharge, n, slope, k, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_profile_class")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: n
      real(c_double), value :: slope
      real(c_double), value :: k
      real(c_double), value :: g
      integer(c_int32_t), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_profile_class
    function fc_standard_step_profile(section, reach, depth, stations, stations_len, depths_len, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_standard_step_profile")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      type(fc_reach), intent(in) :: reach
      real(c_double), value :: depth
      real(c_double), intent(in) :: stations(*)
      integer(c_size_t), value :: stations_len
      integer(c_size_t), value :: depths_len
      real(c_double), intent(inout) :: out(*)
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_standard_step_profile
    function fc_manning_roughness(section, depth, discharge, slope, k, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_manning_roughness")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: slope
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_manning_roughness
    function fc_chezy_coefficient(section, depth, discharge, slope, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_chezy_coefficient")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: discharge
      real(c_double), value :: slope
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_chezy_coefficient
    function fc_mean_boundary_shear_stress(section, depth, slope, density, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_mean_boundary_shear_stress")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      type(fc_section), intent(in) :: section
      real(c_double), value :: depth
      real(c_double), value :: slope
      real(c_double), value :: density
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_mean_boundary_shear_stress
    function fc_trapezoidal_weir_discharge(width, side_slope, head, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_trapezoidal_weir_discharge")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: width
      real(c_double), value :: side_slope
      real(c_double), value :: head
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_trapezoidal_weir_discharge
    function fc_trapezoidal_weir_head(width, side_slope, discharge, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_trapezoidal_weir_head")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: width
      real(c_double), value :: side_slope
      real(c_double), value :: discharge
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_trapezoidal_weir_head
    function fc_v_notch_weir_head(angle, discharge, cd, g, out, detail) result(status) &
        bind(c, name="rm_fluidchannel_v_notch_weir_head")
      import :: c_int32_t, c_size_t, c_double, fc_section, fc_reach, fc_culvert, fc_error_detail
      real(c_double), value :: angle
      real(c_double), value :: discharge
      real(c_double), value :: cd
      real(c_double), value :: g
      real(c_double), intent(out) :: out
      type(fc_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: status
    end function fc_v_notch_weir_head
  end interface

contains

  !> Rectangular section of the given width.
  pure function fc_rectangle(width) result(s)
    real(c_double), intent(in) :: width
    type(fc_section) :: s
    s%kind = FC_SECTION_RECTANGULAR
    s%width = width
  end function fc_rectangle

  !> Trapezoidal section: bottom width and side slope (horizontal over vertical).
  pure function fc_trapezoid(bottom_width, side_slope) result(s)
    real(c_double), intent(in) :: bottom_width, side_slope
    type(fc_section) :: s
    s%kind = FC_SECTION_TRAPEZOIDAL
    s%bottom_width = bottom_width
    s%side_slope = side_slope
  end function fc_trapezoid

  !> Triangular section of the given side slope.
  pure function fc_triangle(side_slope) result(s)
    real(c_double), intent(in) :: side_slope
    type(fc_section) :: s
    s%kind = FC_SECTION_TRIANGULAR
    s%side_slope = side_slope
  end function fc_triangle

  !> Circular section of the given diameter.
  pure function fc_circle(diameter) result(s)
    real(c_double), intent(in) :: diameter
    type(fc_section) :: s
    s%kind = FC_SECTION_CIRCULAR
    s%diameter = diameter
  end function fc_circle

  !> Culvert with a circular barrel.
  pure function fc_circular_barrel(diameter, length, n, entrance_loss) result(c)
    real(c_double), intent(in) :: diameter, length, n, entrance_loss
    type(fc_culvert) :: c
    c%barrel = FC_BARREL_CIRCULAR
    c%diameter = diameter
    c%length = length
    c%n = n
    c%entrance_loss = entrance_loss
  end function fc_circular_barrel

  !> Culvert with a box barrel.
  pure function fc_box_barrel(span, rise, length, n, entrance_loss) result(c)
    real(c_double), intent(in) :: span, rise, length, n, entrance_loss
    type(fc_culvert) :: c
    c%barrel = FC_BARREL_BOX
    c%span = span
    c%rise = rise
    c%length = length
    c%n = n
    c%entrance_loss = entrance_loss
  end function fc_box_barrel

  !> Kind of an error code: 0 ok, 1 invalid input, 2 out of range, 3 no value, and so on.
  function fc_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function fc_error_kind

  !> Name of the kind of an error code, for example "invalid_input".
  function fc_error_kind_name(code) result(name)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: name
    name = c_string(c_error_kind_name(code))
  end function fc_error_kind_name

  !> Version of the C library.
  function fc_version() result(text)
    character(len=:), allocatable :: text
    text = c_string(c_version())
  end function fc_version

  !> Name of the input at fault, from an error detail.
  function fc_detail_field(detail) result(text)
    type(fc_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%field)
  end function fc_detail_field

  !> Reason of an error, from an error detail.
  function fc_detail_reason(detail) result(text)
    type(fc_error_detail), intent(in) :: detail
    character(len=:), allocatable :: text
    text = from_chars(detail%reason)
  end function fc_detail_reason

  function from_chars(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(len=:), allocatable :: text
    integer :: i, n
    n = size(chars)
    do i = 1, size(chars)
      if (chars(i) == c_null_char) then
        n = i - 1
        exit
      end if
    end do
    allocate (character(len=n) :: text)
    do i = 1, n
      text(i:i) = chars(i)
    end do
  end function from_chars

  function c_string(p) result(text)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n
    if (.not. c_associated(p)) then
      text = ""
      return
    end if
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n + 1])
    text = from_chars(chars)
  end function c_string

end module ricemath_fluidchannel_plain
