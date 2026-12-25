!> Replays the parabola, compound-section and sediment rows of tests/data/shapes.tsv and
!> tests/data/sediment.tsv through the Fortran binding at the relative tolerance 1e-13 of the
!> Rust tests, then checks that one invalid input of each family returns an error code.
program expansion
  use, intrinsic :: iso_c_binding
  use ricemath_fluidchannel
  implicit none

  integer :: failures = 0, rows = 0
  real(c_double), parameter :: rel = 1.0e-13_c_double

  call replay_file("../tests/data/shapes.tsv")
  call replay_file("../tests/data/sediment.tsv")
  call check_invalid()

  print '(a,i0,a,i0)', "expansion rows ", rows, ", failures ", failures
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

  subroutine replay_file(path)
    character(len=*), intent(in) :: path
    character(len=1200) :: line
    character(len=100) :: fld(12)
    integer :: unit, ios, n, i
    real(c_double) :: a(9), want, y
    integer(c_int32_t) :: status
    type(fc_error_detail) :: detail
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
      a = 0.0_c_double
      do i = 1, 9
        if (i + 1 <= n - 1) then
          if (trim(fld(i + 1)) /= "-") a(i) = number(fld(i + 1))
        end if
      end do
      want = number(fld(n))
      y = 0.0_c_double
      status = call_function(trim(fld(1)), a, y, detail)
      if (status /= 0) then
        call fail(trim(fld(1)) // " returned a status")
      else if (.not. abs(y - want) <= rel * abs(want)) then
        call fail(trim(fld(1)))
        print *, "  got ", y, " want ", want
      end if
    end do
    close (unit)
  end subroutine replay_file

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

  subroutine expect_error(label, status)
    character(len=*), intent(in) :: label
    integer(c_int32_t), intent(in) :: status
    if (status == 0) call fail(label // " accepted bad input")
  end subroutine expect_error

  subroutine check_invalid()
    real(c_double) :: y
    type(fc_error_detail) :: detail
    call expect_error("parabola_area, c below 0", fc_parabola_area(-1.0_c_double, 1.0_c_double, y, detail))
    call expect_error("parabola_wetted_perimeter, c below 0", &
      fc_parabola_wetted_perimeter(-1.0_c_double, 1.0_c_double, y, detail))
    call expect_error("compound_flow_area, depth below 0", &
      fc_compound_flow_area(2.0_c_double, 0.0_c_double, 1.0_c_double, 2.0_c_double, 2.0_c_double, &
                            -1.0_c_double, y, detail))
    call expect_error("shields_parameter, grain diameter 0", &
      fc_shields_parameter(1.0_c_double, 2650.0_c_double, 1000.0_c_double, 0.0_c_double, 9.81_c_double, y, detail))
    call expect_error("critical_shear_stress, grain diameter 0", &
      fc_critical_shear_stress(0.047_c_double, 2650.0_c_double, 1000.0_c_double, 0.0_c_double, 9.81_c_double, y, detail))
    call expect_error("bedload_mpm, grain diameter 0", &
      fc_bedload_mpm(1.0_c_double, 1.0_c_double, 2.0_c_double, 1.0_c_double, 0.0_c_double, 2.0_c_double, y, detail))
    call expect_error("bedload_eb, grain diameter 0", &
      fc_bedload_eb(1.0_c_double, 1.0_c_double, 2.0_c_double, 1.0_c_double, 0.0_c_double, 2.0_c_double, &
                    1.0e-6_c_double, y, detail))
  end subroutine check_invalid

end program expansion
