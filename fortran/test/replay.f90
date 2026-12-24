!> Replays every row of tests/fixtures/values.tsv through the Fortran binding, then checks
!> the functions that the fixture does not list against the C results of related functions,
!> and checks that bad input returns an error code and does not stop the process.
program replay
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_fluidchannel
  implicit none

  integer :: failures = 0, rows = 0, error_rows = 0, value_rows = 0
  real(c_double), parameter :: eps = epsilon(1.0_c_double)
  character(len=*), parameter :: default_path = "../tests/fixtures/values.tsv"

  call replay_fixture()
  call check_related_functions()
  call check_errors_do_not_stop()

  print '(a,i0,a,i0,a,i0,a,i0)', "fixture rows ", rows, ", value rows ", value_rows, &
    ", error rows ", error_rows, ", failures ", failures
  if (rows < 2000 .or. failures > 0) error stop "FAIL"
  print '(a)', "PASS"

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 20) print '(a)', "FAIL: " // text
  end subroutine fail

  subroutine expect_close(label, got, want, tol)
    character(len=*), intent(in) :: label
    real(c_double), intent(in) :: got, want, tol
    if (.not. abs(got - want) <= tol) then
      call fail(label)
      print *, "  got ", got, " want ", want
    end if
  end subroutine expect_close

  subroutine split(line, fld, n)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: fld(:)
    integer, intent(out) :: n
    integer :: i, start
    n = 0
    fld = ""
    start = 1
    do i = 1, len_trim(line) + 1
      if (i > len_trim(line) .or. line(min(i, len(line)):min(i, len(line))) == achar(9)) then
        if (n < size(fld)) then
          n = n + 1
          fld(n) = line(start:i - 1)
        end if
        start = i + 1
      end if
    end do
  end subroutine split

  function number(text) result(v)
    character(len=*), intent(in) :: text
    real(c_double) :: v
    integer :: ios
    read (text, *, iostat=ios) v
    if (ios /= 0) then
      v = ieee_value(v, ieee_quiet_nan)
      call fail("cannot read number " // trim(text))
    end if
  end function number

  !> Section or barrel of a variant such as trap/2/1.5@8. Fills dimensions d and the step count.
  subroutine parse_variant(variant, kind, d, steps)
    character(len=*), intent(in) :: variant
    character(len=*), intent(out) :: kind
    real(c_double), intent(out) :: d(2)
    integer(c_int32_t), intent(out) :: steps
    integer :: at, p1, p2, ios
    character(len=:), allocatable :: body
    d = 0.0_c_double
    steps = 0
    kind = "-"
    at = index(variant, "@")
    body = trim(variant)
    if (at > 0) then
      read (variant(at + 1:), *, iostat=ios) steps
      body = variant(1:at - 1)
    end if
    if (body == "-") return
    p1 = index(body, "/")
    kind = body(1:p1 - 1)
    p2 = index(body(p1 + 1:), "/")
    if (p2 == 0) then
      d(1) = number(body(p1 + 1:))
    else
      d(1) = number(body(p1 + 1:p1 + p2 - 1))
      d(2) = number(body(p1 + p2 + 1:))
    end if
  end subroutine parse_variant

  function make_section(kind, d) result(s)
    character(len=*), intent(in) :: kind
    real(c_double), intent(in) :: d(2)
    type(fc_section) :: s
    select case (kind)
    case ("rect")
      s = fc_rectangle(d(1))
    case ("trap")
      s = fc_trapezoid(d(1), d(2))
    case ("tri")
      s = fc_triangle(d(1))
    case ("circ")
      s = fc_circle(d(1))
    end select
  end function make_section

  !> Calls the function of the given name with the fixture arguments, in the order of the C header.
  function call_function(name, variant, a, y, detail) result(status)
    character(len=*), intent(in) :: name, variant
    real(c_double), intent(in) :: a(8)
    real(c_double), intent(out) :: y
    type(fc_error_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    character(len=8) :: kind
    real(c_double) :: d(2)
    integer(c_int32_t) :: steps
    type(fc_section) :: s
    type(fc_reach) :: r
    type(fc_culvert) :: c

    call parse_variant(variant, kind, d, steps)
    s = make_section(kind, d)
    r = fc_reach(a(1), a(2), a(3), a(4), a(5))
    if (kind == "circ") c = fc_circular_barrel(d(1), a(2), a(3), a(4))
    if (kind == "box") c = fc_box_barrel(d(1), d(2), a(2), a(3), a(4))
    y = 0.0_c_double
    select case (name)
    case ("flow_area")
      status = fc_flow_area(s, a(1), y, detail)
    case ("wetted_perimeter")
      status = fc_wetted_perimeter(s, a(1), y, detail)
    case ("top_width")
      status = fc_top_width(s, a(1), y, detail)
    case ("hydraulic_radius")
      status = fc_hydraulic_radius(s, a(1), y, detail)
    case ("centroid_depth")
      status = fc_centroid_depth(s, a(1), y, detail)
    case ("froude_number")
      status = fc_froude_number(s, a(1), a(2), a(3), y, detail)
    case ("critical_depth")
      status = fc_critical_depth(s, a(1), a(2), y, detail)
    case ("specific_energy")
      status = fc_specific_energy(s, a(1), a(2), a(3), y, detail)
    case ("alternate_depth")
      status = fc_alternate_depth(s, a(1), a(2), a(3), y, detail)
    case ("specific_force")
      status = fc_specific_force(s, a(1), a(2), a(3), y, detail)
    case ("sequent_depth")
      status = fc_sequent_depth(s, a(1), a(2), a(3), y, detail)
    case ("jump_head_loss")
      status = fc_jump_head_loss(s, a(1), a(2), a(3), y, detail)
    case ("manning_discharge")
      status = fc_manning_discharge(s, a(1), a(2), a(3), a(4), y, detail)
    case ("chezy_discharge")
      status = fc_chezy_discharge(s, a(1), a(2), a(3), y, detail)
    case ("critical_slope")
      status = fc_critical_slope(s, a(1), a(2), a(3), a(4), y, detail)
    case ("normal_depth")
      status = fc_normal_depth(s, a(1), a(2), a(3), a(4), y, detail)
    case ("chezy_normal_depth")
      status = fc_chezy_normal_depth(s, a(1), a(2), a(3), y, detail)
    case ("friction_slope")
      status = fc_friction_slope(s, a(1), a(2), a(3), a(4), y, detail)
    case ("gvf_slope")
      status = fc_gvf_slope(s, a(1), a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("standard_step_depth")
      status = fc_standard_step_depth(s, r, a(6), a(7), y, detail)
    case ("direct_step_length")
      status = fc_direct_step_length(s, r, a(6), a(7), steps, y, detail)
    case ("rectangular_weir_discharge")
      status = fc_rectangular_weir_discharge(a(1), a(2), a(3), a(4), y, detail)
    case ("v_notch_weir_discharge")
      status = fc_v_notch_weir_discharge(a(1), a(2), a(3), a(4), y, detail)
    case ("broad_crested_weir_discharge")
      status = fc_broad_crested_weir_discharge(a(1), a(2), a(3), a(4), y, detail)
    case ("rectangular_weir_head")
      status = fc_rectangular_weir_head(a(1), a(2), a(3), a(4), y, detail)
    case ("culvert_full_flow_loss")
      status = fc_culvert_full_flow_loss(c, a(1), a(5), a(6), y, detail)
    case ("culvert_outlet_control_headwater")
      status = fc_culvert_outlet_control_headwater(c, a(1), a(5), a(6), a(7), a(8), y, detail)
    case default
      status = -1
      call fail("unknown function " // name)
    end select
  end function call_function

  subroutine replay_fixture()
    character(len=4096) :: line
    character(len=512) :: fld(17)
    character(len=256) :: path
    real(c_double) :: a(8), y, o, scale, k, x
    type(fc_error_detail) :: detail
    integer :: unit, ios, n, i, plen
    integer(c_int32_t) :: status
    character(len=:), allocatable :: expected_kind, expected_field
    integer :: colon

    call get_environment_variable("RICEMATH_FIXTURE", path, plen)
    if (plen == 0) path = default_path
    open (newunit=unit, file=trim(path), status="old", action="read", iostat=ios)
    if (ios /= 0) then
      call fail("cannot open " // trim(path))
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == "#") cycle
      call split(line, fld, n)
      if (trim(fld(1)) == "function") cycle
      rows = rows + 1
      a = 0.0_c_double
      do i = 1, 8
        if (trim(fld(2 + i)) /= "-") a(i) = number(trim(fld(2 + i)))
      end do
      status = call_function(trim(fld(1)), trim(fld(2)), a, y, detail)
      if (trim(fld(11)) /= "-") then
        error_rows = error_rows + 1
        colon = index(fld(11), ":")
        if (colon > 0) then
          expected_kind = fld(11)(1:colon - 1)
          expected_field = trim(fld(11)(colon + 1:))
        else
          expected_kind = trim(fld(11))
          expected_field = ""
        end if
        if (status == 0) then
          call fail("expected an error: " // trim(fld(1)) // " " // trim(fld(2)) // " " // trim(fld(11)))
          cycle
        end if
        select case (expected_kind)
        case ("InvalidInput")
          if (fc_error_kind(status) /= FC_INVALID_INPUT) call fail("kind " // trim(fld(1)) // " " // trim(fld(11)))
        case ("OutOfRange")
          if (fc_error_kind(status) /= FC_OUT_OF_RANGE) call fail("kind " // trim(fld(1)) // " " // trim(fld(11)))
        case ("NoValue")
          if (fc_error_kind(status) /= FC_NO_VALUE) call fail("kind " // trim(fld(1)) // " " // trim(fld(11)))
        end select
        if (len(expected_field) > 0) then
          if (fc_detail_field(detail) /= expected_field) &
            call fail("field " // trim(fld(1)) // " " // trim(fld(2)) // " want " // expected_field // " got " // fc_detail_field(detail))
        end if
      else
        value_rows = value_rows + 1
        if (status /= 0) then
          call fail("unexpected error " // trim(fld(1)) // " " // trim(fld(2)) // " " // fc_error_kind_name(status))
          cycle
        end if
        o = number(trim(fld(12)))
        scale = number(trim(fld(14)))
        k = number(trim(fld(15)))
        if (.not. abs(y - o) <= k * eps * scale) then
          call fail("route O " // trim(fld(1)) // " " // trim(fld(2)))
          print *, "  got ", y, " want ", o
        end if
        if (trim(fld(16)) /= "-") then
          x = number(trim(fld(16)))
          if (.not. abs(y - x) <= k * eps * scale + abs(x - o)) call fail("route X " // trim(fld(1)))
        end if
      end if
    end do
    close (unit)
  end subroutine replay_fixture

  !> Functions that the fixture does not list: compare with the C result of a related function.
  subroutine check_related_functions()
    type(fc_section) :: s, t
    type(fc_reach) :: r
    type(fc_culvert) :: c
    type(fc_error_detail) :: det
    real(c_double) :: q, h, back, yc, e, n_back, c_back, st(3), profile(3)
    integer(c_int32_t) :: status, code
    real(c_double), parameter :: tol = 1.0e-9_c_double

    s = fc_rectangle(3.0_c_double)
    t = fc_trapezoid(2.0_c_double, 1.5_c_double)

    ! Manning roughness and Chezy coefficient invert the discharge functions.
    status = fc_manning_discharge(s, 1.0_c_double, 0.03_c_double, 0.001_c_double, 1.0_c_double, q)
    if (status /= 0) call fail("manning_discharge")
    status = fc_manning_roughness(s, 1.0_c_double, q, 0.001_c_double, 1.0_c_double, n_back)
    if (status /= 0) call fail("manning_roughness")
    call expect_close("manning_roughness", n_back, 0.03_c_double, tol)
    status = fc_chezy_discharge(s, 1.0_c_double, 40.0_c_double, 0.001_c_double, q)
    status = fc_chezy_coefficient(s, 1.0_c_double, q, 0.001_c_double, c_back)
    if (status /= 0) call fail("chezy_coefficient")
    call expect_close("chezy_coefficient", c_back, 40.0_c_double, 1.0e-7_c_double)

    ! Minimum specific energy is the specific energy at the critical depth.
    status = fc_critical_depth(t, 4.0_c_double, 9.80665_c_double, yc)
    status = fc_specific_energy(t, yc, 4.0_c_double, 9.80665_c_double, e)
    status = fc_minimum_specific_energy(t, 4.0_c_double, 9.80665_c_double, h)
    if (status /= 0) call fail("minimum_specific_energy")
    call expect_close("minimum_specific_energy", h, e, 1.0e-7_c_double)

    ! The discharge at a depth and its energy returns the discharge.
    status = fc_specific_energy(s, 1.2_c_double, 5.0_c_double, 9.80665_c_double, e)
    status = fc_energy_discharge(s, 1.2_c_double, e, 9.80665_c_double, q)
    if (status /= 0) call fail("energy_discharge")
    call expect_close("energy_discharge", q, 5.0_c_double, 1.0e-7_c_double)
    status = fc_max_discharge_at_energy(s, e, 9.80665_c_double, q)
    if (status /= 0) call fail("max_discharge_at_energy")
    if (.not. q >= 5.0_c_double - 1.0e-7_c_double) call fail("max_discharge_at_energy is below a discharge at that energy")

    ! Mean boundary shear stress is density * g * hydraulic radius * slope.
    status = fc_hydraulic_radius(s, 1.0_c_double, back)
    status = fc_mean_boundary_shear_stress(s, 1.0_c_double, 0.001_c_double, 1000.0_c_double, 9.80665_c_double, q)
    if (status /= 0) call fail("mean_boundary_shear_stress")
    call expect_close("mean_boundary_shear_stress", q, 1000.0_c_double * 9.80665_c_double * back * 0.001_c_double, 1.0e-8_c_double)

    ! Weir head functions invert the discharge functions.
    status = fc_trapezoidal_weir_discharge(1.0_c_double, 0.5_c_double, 0.3_c_double, 0.62_c_double, 9.80665_c_double, q)
    if (status /= 0) call fail("trapezoidal_weir_discharge")
    status = fc_trapezoidal_weir_head(1.0_c_double, 0.5_c_double, q, 0.62_c_double, 9.80665_c_double, h)
    if (status /= 0) call fail("trapezoidal_weir_head")
    call expect_close("trapezoidal_weir_head", h, 0.3_c_double, 1.0e-9_c_double)
    status = fc_v_notch_weir_discharge(1.5_c_double, 0.3_c_double, 0.58_c_double, 9.80665_c_double, q)
    status = fc_v_notch_weir_head(1.5_c_double, q, 0.58_c_double, 9.80665_c_double, h)
    if (status /= 0) call fail("v_notch_weir_head")
    call expect_close("v_notch_weir_head", h, 0.3_c_double, 1.0e-9_c_double)

    ! Culvert discharge functions invert the loss and headwater functions.
    c = fc_box_barrel(2.0_c_double, 1.5_c_double, 30.0_c_double, 0.013_c_double, 0.5_c_double)
    status = fc_culvert_full_flow_loss(c, 3.0_c_double, 1.0_c_double, 9.80665_c_double, e)
    status = fc_culvert_full_flow_discharge(c, e, 1.0_c_double, 9.80665_c_double, q)
    if (status /= 0) call fail("culvert_full_flow_discharge")
    call expect_close("culvert_full_flow_discharge", q, 3.0_c_double, 1.0e-7_c_double)
    status = fc_culvert_outlet_control_headwater(c, 3.0_c_double, 1.0_c_double, 9.80665_c_double, &
                                                 1.0_c_double, 0.01_c_double, h)
    status = fc_culvert_outlet_control_discharge(c, h, 1.0_c_double, 9.80665_c_double, 1.0_c_double, &
                                                 0.01_c_double, q)
    if (status /= 0) call fail("culvert_outlet_control_discharge")
    call expect_close("culvert_outlet_control_discharge", q, 3.0_c_double, 1.0e-7_c_double)

    ! The profile class is one of the 12 codes. The standard-step profile matches the single step.
    status = fc_profile_class(s, 1.5_c_double, 2.0_c_double, 0.03_c_double, 0.001_c_double, 1.0_c_double, &
                              9.80665_c_double, code)
    if (status /= 0 .or. code < 1 .or. code > 12) call fail("profile_class")
    r = fc_reach(2.0_c_double, 0.03_c_double, 0.001_c_double, 1.0_c_double, 9.80665_c_double)
    st = [10.0_c_double, 20.0_c_double, 30.0_c_double]
    profile = 0.0_c_double
    status = fc_standard_step_profile(s, r, 1.5_c_double, st, 3_c_size_t, 3_c_size_t, profile, det)
    if (status /= 0) call fail("standard_step_profile")
    status = fc_standard_step_depth(s, r, 1.5_c_double, 10.0_c_double, h)
    call expect_close("standard_step_profile first station", profile(1), h, 1.0e-9_c_double)
  end subroutine check_related_functions

  !> Bad input gives an error code and detail; the program goes on.
  subroutine check_errors_do_not_stop()
    type(fc_error_detail) :: det
    real(c_double) :: y
    integer(c_int32_t) :: status

    status = fc_flow_area(fc_circle(1.2_c_double), 1.8_c_double, y, det)
    if (status == 0 .or. fc_error_kind(status) /= FC_INVALID_INPUT) call fail("circle depth above diameter")
    if (fc_detail_field(det) /= "depth") call fail("detail field of circle depth")
    if (len(fc_detail_reason(det)) == 0) call fail("detail reason")
    status = fc_flow_area(fc_rectangle(-1.0_c_double), 1.0_c_double, y)
    if (status == 0) call fail("negative width without detail")
    status = fc_manning_discharge(fc_rectangle(3.0_c_double), 1.0_c_double, 0.0_c_double, &
                                  0.001_c_double, 1.0_c_double, y, det)
    if (status == 0) call fail("zero roughness")
    status = fc_flow_area(fc_rectangle(3.0_c_double), ieee_value(y, ieee_quiet_nan), y, det)
    if (status == 0) call fail("nan depth")
    status = fc_flow_area(fc_rectangle(3.0_c_double), 1.0_c_double, y, det)
    if (status /= 0 .or. fc_detail_field(det) /= "") call fail("a good call after errors")
    if (fc_error_kind_name(FC_INVALID_INPUT) /= "invalid_input") call fail("error kind name")
    if (len(fc_version()) == 0) call fail("version")
  end subroutine check_errors_do_not_stop

end program replay
