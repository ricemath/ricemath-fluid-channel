!> Replays the measured forms of the parabola, compound-section and sediment functions, of
!> sequent_depth and of standard_step_depth. Each reference row of tests/data/shapes.tsv and
!> tests/data/sediment.tsv gives the value at the relative tolerance 1e-13 of the Rust tests; the
!> gradient is checked against a central difference of the plain function; the deviation of the
!> result is checked against |gradient| times the deviation of one input; one invalid input of
!> each family must return an error code.
program uncertain_forms
  use, intrinsic :: iso_c_binding
  use ricemath_fluidchannel
  implicit none

  integer :: failures = 0, rows = 0
  real(c_double), parameter :: rel = 1.0e-13_c_double

  call replay_file("../tests/data/shapes.tsv")
  call replay_file("../tests/data/sediment.tsv")
  call check_section_forms()
  call check_invalid()

  print '(a,i0,a,i0)', "uncertain form rows ", rows, ", failures ", failures
  if (rows /= 64 .or. failures > 0) error stop "FAIL"
  print '(a)', "PASS"

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    if (failures <= 20) print '(a)', "FAIL: " // text
  end subroutine fail

  subroutine split(line, fld, n)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: fld(:)
    integer, intent(out) :: n
    integer :: i, start, last
    n = 0
    fld = ""
    start = 1
    last = len_trim(line)
    do i = 1, last + 1
      if (i > last) then
        if (n < size(fld)) then
          n = n + 1
          fld(n) = line(start:last)
        end if
      else if (line(i:i) == achar(9)) then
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
    v = 0.0_c_double
    read (text, *, iostat=ios) v
    if (ios /= 0) call fail("cannot read number " // trim(text))
  end function number


  !> The plain call, for the reference value and the central difference.
  function call_function(name, a, y, detail) result(status)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(9)
    real(c_double), intent(out) :: y
    type(fc_error_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    status = -1
    select case (name)
    case ("parabola_area")
      status = fc_parabola_area(a(1), a(2), y, detail)
    case ("parabola_wetted_perimeter")
      status = fc_parabola_wetted_perimeter(a(1), a(2), y, detail)
    case ("parabola_top_width")
      status = fc_parabola_top_width(a(1), a(2), y, detail)
    case ("parabola_hydraulic_radius")
      status = fc_parabola_hydraulic_radius(a(1), a(2), y, detail)
    case ("compound_flow_area")
      status = fc_compound_flow_area(a(1), a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("compound_wetted_perimeter")
      status = fc_compound_wetted_perimeter(a(1), a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("compound_top_width")
      status = fc_compound_top_width(a(1), a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("compound_hydraulic_radius")
      status = fc_compound_hydraulic_radius(a(1), a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("compound_conveyance_dcm")
      status = fc_compound_conveyance_dcm(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), a(9), y, detail)
    case ("compound_conveyance_scm")
      status = fc_compound_conveyance_scm(a(1), a(2), a(3), a(4), a(5), a(6), a(7), a(8), a(9), y, detail)
    case ("shields_parameter")
      status = fc_shields_parameter(a(1), a(3), a(4), a(5), a(6), y, detail)
    case ("critical_shear_stress")
      status = fc_critical_shear_stress(a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("bedload_mpm")
      status = fc_bedload_mpm(a(1), a(2), a(3), a(4), a(5), a(6), y, detail)
    case ("bedload_eb")
      status = fc_bedload_eb(a(1), a(2), a(3), a(4), a(5), a(6), a(7), y, detail)
    case default
      call fail("unknown function " // name)
    end select
  end function call_function


  !> Positions in a(1:9) of the inputs of a function, in call order.
  subroutine positions(name, n, pos)
    character(len=*), intent(in) :: name
    integer, intent(out) :: n, pos(9)
    n = 0
    pos = 0
    select case (name)
    case ("parabola_area")
      n = 2
      pos(1:n) = [1, 2]
    case ("parabola_wetted_perimeter")
      n = 2
      pos(1:n) = [1, 2]
    case ("parabola_top_width")
      n = 2
      pos(1:n) = [1, 2]
    case ("parabola_hydraulic_radius")
      n = 2
      pos(1:n) = [1, 2]
    case ("compound_flow_area")
      n = 6
      pos(1:n) = [1, 2, 3, 4, 5, 6]
    case ("compound_wetted_perimeter")
      n = 6
      pos(1:n) = [1, 2, 3, 4, 5, 6]
    case ("compound_top_width")
      n = 6
      pos(1:n) = [1, 2, 3, 4, 5, 6]
    case ("compound_hydraulic_radius")
      n = 6
      pos(1:n) = [1, 2, 3, 4, 5, 6]
    case ("compound_conveyance_dcm")
      n = 9
      pos(1:n) = [1, 2, 3, 4, 5, 6, 7, 8, 9]
    case ("compound_conveyance_scm")
      n = 9
      pos(1:n) = [1, 2, 3, 4, 5, 6, 7, 8, 9]
    case ("shields_parameter")
      n = 5
      pos(1:n) = [1, 3, 4, 5, 6]
    case ("critical_shear_stress")
      n = 5
      pos(1:n) = [2, 3, 4, 5, 6]
    case ("bedload_mpm")
      n = 6
      pos(1:n) = [1, 2, 3, 4, 5, 6]
    case ("bedload_eb")
      n = 7
      pos(1:n) = [1, 2, 3, 4, 5, 6, 7]
    case default
      call fail("unknown function " // name)
    end select
  end subroutine positions

  !> The measured call with the inputs a(pos) and the deviations sd(pos).
  function call_measured(name, a, sd, out, detail) result(status)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: a(9), sd(9)
    type(fc_measured_out), intent(out) :: out
    type(fc_error_detail), intent(out) :: detail
    integer(c_int32_t) :: status
    type(fc_measured) :: m(9)
    integer :: n, pos(9), i
    call positions(name, n, pos)
    do i = 1, n
      m(i) = fc_measured(a(pos(i)), sd(pos(i)))
    end do
    status = -1
    select case (name)
    case ("parabola_area")
      status = fc_parabola_area(m(1), m(2), out, detail)
    case ("parabola_wetted_perimeter")
      status = fc_parabola_wetted_perimeter(m(1), m(2), out, detail)
    case ("parabola_top_width")
      status = fc_parabola_top_width(m(1), m(2), out, detail)
    case ("parabola_hydraulic_radius")
      status = fc_parabola_hydraulic_radius(m(1), m(2), out, detail)
    case ("compound_flow_area")
      status = fc_compound_flow_area(m(1), m(2), m(3), m(4), m(5), m(6), out, detail)
    case ("compound_wetted_perimeter")
      status = fc_compound_wetted_perimeter(m(1), m(2), m(3), m(4), m(5), m(6), out, detail)
    case ("compound_top_width")
      status = fc_compound_top_width(m(1), m(2), m(3), m(4), m(5), m(6), out, detail)
    case ("compound_hydraulic_radius")
      status = fc_compound_hydraulic_radius(m(1), m(2), m(3), m(4), m(5), m(6), out, detail)
    case ("compound_conveyance_dcm")
      status = fc_compound_conveyance_dcm(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), m(9), out, detail)
    case ("compound_conveyance_scm")
      status = fc_compound_conveyance_scm(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), m(9), out, detail)
    case ("shields_parameter")
      status = fc_shields_parameter(m(1), m(2), m(3), m(4), m(5), out, detail)
    case ("critical_shear_stress")
      status = fc_critical_shear_stress(m(1), m(2), m(3), m(4), m(5), out, detail)
    case ("bedload_mpm")
      status = fc_bedload_mpm(m(1), m(2), m(3), m(4), m(5), m(6), out, detail)
    case ("bedload_eb")
      status = fc_bedload_eb(m(1), m(2), m(3), m(4), m(5), m(6), m(7), out, detail)
    end select
  end function call_measured

  subroutine replay_file(path)
    character(len=*), intent(in) :: path
    character(len=1200) :: line
    character(len=100) :: fld(12)
    integer :: unit, ios, n
    open (newunit=unit, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
      call fail("cannot open " // path)
      return
    end if
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == "#" .or. line(1:9) == "function" // achar(9)) cycle
      call split(line, fld, n)
      rows = rows + 1
      call check_row(trim(fld(1)), fld, n)
    end do
    close (unit)
  end subroutine replay_file

  subroutine check_row(name, fld, n)
    character(len=*), intent(in) :: name
    character(len=*), intent(in) :: fld(:)
    integer, intent(in) :: n
    real(c_double) :: a(9), sd(9), up(9), down(9), want, y, y2, h, slope, got, scale
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    integer :: i, k, count, pos(9)
    integer(c_int32_t) :: status
    a = 0.0_c_double
    do i = 1, 9
      if (i + 1 <= n - 1) then
        if (trim(fld(i + 1)) /= "-") a(i) = number(fld(i + 1))
      end if
    end do
    want = number(fld(n))
    sd = 0.0_c_double
    status = call_measured(name, a, sd, out, detail)
    if (status /= 0) then
      call fail(name // " measured call returned a status")
      return
    end if
    if (.not. abs(out%value - want) <= rel * abs(want)) call fail(name // " value")
    if (out%std_dev /= 0.0_c_double) call fail(name // " exact inputs give a deviation")
    call positions(name, count, pos)
    status = call_function(name, a, y, detail)
    if (out%value /= y) call fail(name // " value differs from the plain function")
    do k = 1, count
      h = max(abs(a(pos(k))), 1.0e-3_c_double) * 1.0e-6_c_double
      up = a
      down = a
      up(pos(k)) = a(pos(k)) + h
      down(pos(k)) = a(pos(k)) - h
      if (call_function(name, up, y, detail) /= 0) cycle
      if (call_function(name, down, y2, detail) /= 0) cycle
      slope = (y - y2) / (2.0_c_double * h)
      sd = 0.0_c_double
      sd(pos(k)) = 1.0e-3_c_double
      if (call_measured(name, a, sd, out, detail) /= 0) cycle
      if (out%note /= 0) cycle
      ! near a step of the function the library may give a one-sided slope; the note says so.
      got = out%std_dev
      scale = abs(slope) * 1.0e-3_c_double
      if (abs(out%gradient(k) - slope) > 1.0e-4_c_double * max(abs(slope), 1.0e-12_c_double)) then
        call fail(name // " gradient")
      end if
      if (abs(got - scale) > 1.0e-4_c_double * max(scale, 1.0e-12_c_double)) call fail(name // " deviation")
    end do
  end subroutine check_row

  !> sequent_depth and standard_step_depth: the measured form with exact inputs gives the plain value.
  subroutine check_section_forms()
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    type(fc_reach_u) :: ru
    type(fc_reach) :: r
    real(c_double) :: plain
    integer(c_int32_t) :: status
    status = fc_sequent_depth(fc_rectangle(3.0_c_double), 0.5_c_double, 5.0_c_double, 9.80665_c_double, plain)
    if (status /= 0) call fail("sequent_depth plain")
    status = fc_sequent_depth(fc_rectangle(fc_exact(3.0_c_double)), fc_exact(0.5_c_double), &
                              fc_exact(5.0_c_double), fc_exact(9.80665_c_double), out, detail)
    if (status /= 0) call fail("sequent_depth measured")
    if (out%value /= plain .or. out%std_dev /= 0.0_c_double) call fail("sequent_depth exact value")
    status = fc_sequent_depth(fc_rectangle(fc_exact(3.0_c_double)), fc_measured(0.5_c_double, 0.01_c_double), &
                              fc_exact(5.0_c_double), fc_exact(9.80665_c_double), out, detail)
    if (status /= 0) call fail("sequent_depth with a deviation")
    if (.not. out%std_dev > 0.0_c_double) call fail("sequent_depth deviation is zero")
    r = fc_reach(2.0_c_double, 0.03_c_double, 0.001_c_double, 1.0_c_double, 9.80665_c_double)
    status = fc_standard_step_depth(fc_rectangle(3.0_c_double), r, 1.5_c_double, 10.0_c_double, plain)
    if (status /= 0) call fail("standard_step_depth plain")
    ru%discharge = fc_exact(2.0_c_double)
    ru%n = fc_exact(0.03_c_double)
    ru%slope = fc_exact(0.001_c_double)
    ru%k = fc_exact(1.0_c_double)
    ru%g = fc_exact(9.80665_c_double)
    status = fc_standard_step_depth(fc_rectangle(fc_exact(3.0_c_double)), ru, fc_exact(1.5_c_double), &
                                    fc_exact(10.0_c_double), out, detail)
    if (status /= 0) call fail("standard_step_depth measured")
    if (out%value /= plain .or. out%std_dev /= 0.0_c_double) call fail("standard_step_depth exact value")
    ru%n = fc_measured(0.03_c_double, 0.003_c_double)
    status = fc_standard_step_depth(fc_rectangle(fc_exact(3.0_c_double)), ru, fc_exact(1.5_c_double), &
                                    fc_exact(10.0_c_double), out, detail)
    if (status /= 0) call fail("standard_step_depth with a deviation")
    if (.not. out%std_dev > 0.0_c_double) call fail("standard_step_depth deviation is zero")
    if (trim(out%note_input_name) /= "" .and. out%n_inputs /= 9) call fail("standard_step_depth input count")
  end subroutine check_section_forms

  subroutine expect_error(label, status)
    character(len=*), intent(in) :: label
    integer(c_int32_t), intent(in) :: status
    if (status == 0) call fail(label // " accepted bad input")
  end subroutine expect_error

  subroutine check_invalid()
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    type(fc_reach_u) :: ru
    real(c_double) :: a(9), sd(9)
    a = [1.5_c_double, 4.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double, 0.0_c_double, &
         0.0_c_double, 0.0_c_double, 0.0_c_double]
    sd = 0.0_c_double
    a(1) = -1.0_c_double
    call expect_error("parabola_area, c below 0", call_measured("parabola_area", a, sd, out, detail))
    a(1) = 1.5_c_double
    sd(1) = -0.1_c_double
    call expect_error("parabola_area, a negative deviation", call_measured("parabola_area", a, sd, out, detail))
    a = [1.0_c_double, 2650.0_c_double, 1000.0_c_double, 0.0_c_double, 9.81_c_double, 0.0_c_double, &
         0.0_c_double, 0.0_c_double, 0.0_c_double]
    sd = 0.0_c_double
    call expect_error("shields_parameter, grain diameter 0", call_measured("shields_parameter", a, sd, out, detail))
    call expect_error("sequent_depth, depth 0", &
      fc_sequent_depth(fc_rectangle(fc_exact(3.0_c_double)), fc_exact(0.0_c_double), fc_exact(5.0_c_double), &
                       fc_exact(9.80665_c_double), out, detail))
    ru%discharge = fc_exact(2.0_c_double)
    ru%n = fc_exact(-0.03_c_double)
    ru%slope = fc_exact(0.001_c_double)
    ru%k = fc_exact(1.0_c_double)
    ru%g = fc_exact(9.80665_c_double)
    call expect_error("standard_step_depth, n below 0", &
      fc_standard_step_depth(fc_rectangle(fc_exact(3.0_c_double)), ru, fc_exact(1.5_c_double), &
                             fc_exact(10.0_c_double), out, detail))
  end subroutine check_invalid

end program uncertain_forms
