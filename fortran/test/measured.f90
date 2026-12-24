!> Checks the measured generics: reference rows of tests/data/uncertain_reference.tsv, plain
!> nominal bits, the full variance sum with and without a correlation matrix, exact inputs,
!> bad standard deviations, input-limit notes and the plain calls through the same names.
program measured_test
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic
  use ricemath_fluidchannel
  implicit none
  integer :: failures = 0
  character(len=*), parameter :: default_path = "../tests/data/uncertain_reference.tsv"

  call check_reference_rows()
  call check_variance_sum()
  call check_exact_inputs()
  call check_bad_deviations()
  call check_near_limit()
  call check_plain_calls()
  if (failures > 0) error stop "FAIL"
  print '(a)', "PASS"

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    failures = failures + 1
    print '(a)', "FAIL: " // text
  end subroutine fail

  subroutine check_reference_rows()
    character(len=1024) :: line
    character(len=256) :: path
    character(len=16) :: name, kind
    real(c_double) :: p1, p2, depth, d1, d2, dd, val
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    integer :: unit, ios, plen, i, rows
    rows = 0
    call get_environment_variable("RICEMATH_UNCERTAIN_REFERENCE", path, plen)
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
      do i = 1, len_trim(line)
        if (line(i:i) == achar(9)) line(i:i) = " "
      end do
      read (line, *, iostat=ios) name
      if (trim(name) /= "flow_area") cycle
      read (line, *, iostat=ios) name, kind, p1, p2, depth, d1, d2, dd, val
      if (ios /= 0 .or. trim(kind) /= "rect") cycle
      rows = rows + 1
      ! the reference gradient is d(area)/d(width), d(area)/d(depth); sd of 0.01 on each.
      if (fc_flow_area(fc_rectangle(measured(p1, 0.01_c_double)), measured(depth, 0.01_c_double), &
                       out, detail) /= FC_OK) then
        call fail("flow_area measured call")
        cycle
      end if
      if (out%value /= val) call fail("flow_area value bits")
      if (abs(out%gradient(1) - d1) > 1.0e-12_c_double * max(1.0_c_double, abs(d1))) call fail("gradient width")
      if (abs(out%gradient(2) - dd) > 1.0e-12_c_double * max(1.0_c_double, abs(dd))) then
        if (abs(out%gradient(3) - dd) > 1.0e-12_c_double * max(1.0_c_double, abs(dd))) call fail("gradient depth")
      end if
    end do
    close (unit)
    if (rows < 2) call fail("no reference rows read")
  end subroutine check_reference_rows

  function measured(v, s) result(m)
    real(c_double), intent(in) :: v, s
    type(fc_measured) :: m
    m%value = v
    m%std_dev = s
  end function measured

  subroutine check_variance_sum()
    type(fc_measured_out) :: a, b
    type(fc_error_detail) :: detail
    real(c_double) :: c(5, 5), want, sdv(5)
    integer :: i, j
    sdv = [0.01_c_double, 0.0_c_double, 0.02_c_double, 0.03_c_double, 0.0_c_double]
    ! inputs of froude_number: width, depth, discharge, g (4 inputs after the section width)
    if (fc_froude_number(fc_rectangle(measured(3.0_c_double, 0.01_c_double)), measured(1.0_c_double, 0.02_c_double), &
                         measured(5.0_c_double, 0.03_c_double), fc_exact(9.81_c_double), a, detail) /= FC_OK) then
      call fail("froude measured")
      return
    end if
    c = 0.0_c_double
    do i = 1, 5
      c(i, i) = 1.0_c_double
    end do
    if (fc_froude_number(fc_rectangle(measured(3.0_c_double, 0.01_c_double)), measured(1.0_c_double, 0.02_c_double), &
                         measured(5.0_c_double, 0.03_c_double), fc_exact(9.81_c_double), b, detail, corr=c) /= FC_OK) then
      call fail("froude measured with identity matrix")
      return
    end if
    if (a%std_dev /= b%std_dev .or. a%value /= b%value) call fail("identity matrix differs from omitted matrix")
    want = 0.0_c_double
    do i = 1, 5
      do j = 1, 5
        want = want + a%gradient(i) * a%gradient(j) * c(i, j) * sdv(i) * sdv(j)
      end do
    end do
    if (abs(sqrt(want) - a%std_dev) > 1.0e-12_c_double * a%std_dev) call fail("variance sum")
    c(2, 3) = 0.5_c_double; c(3, 2) = 0.5_c_double
    if (fc_froude_number(fc_rectangle(measured(3.0_c_double, 0.01_c_double)), measured(1.0_c_double, 0.02_c_double), &
                         measured(5.0_c_double, 0.03_c_double), fc_exact(9.81_c_double), b, detail, corr=c) /= FC_OK) then
      call fail("froude correlated")
      return
    end if
    want = 0.0_c_double
    do i = 1, 5
      do j = 1, 5
        want = want + b%gradient(i) * b%gradient(j) * c(i, j) * sdv(i) * sdv(j)
      end do
    end do
    if (abs(sqrt(want) - b%std_dev) > 1.0e-12_c_double * b%std_dev) call fail("correlated variance sum")
    if (b%std_dev == a%std_dev) call fail("correlation has no effect")
  end subroutine check_variance_sum

  subroutine check_exact_inputs()
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    real(c_double) :: plain
    integer(c_int32_t) :: st
    st = fc_flow_area(fc_rectangle(3.0_c_double), 1.0_c_double, plain, detail)
    if (fc_flow_area(fc_rectangle(fc_exact(3.0_c_double)), fc_exact(1.0_c_double), out, detail) /= FC_OK) then
      call fail("exact call")
      return
    end if
    if (out%std_dev /= 0.0_c_double) call fail("exact inputs give zero deviation")
    if (out%value /= plain) call fail("nominal bits differ from plain")
    if (len(fc_note_text(out)) /= 0) call fail("exact call has a note")
  end subroutine check_exact_inputs

  subroutine check_bad_deviations()
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    real(c_double) :: bad(3)
    integer :: i
    integer(c_int32_t) :: st
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), ieee_value(1.0_c_double, ieee_quiet_nan)]
    do i = 1, 3
      st = fc_flow_area(fc_rectangle(fc_exact(3.0_c_double)), measured(1.0_c_double, bad(i)), out, detail)
      if (st == FC_OK) then
        call fail("bad deviation accepted")
      else if (index(fc_detail_field(detail), "std_dev") == 0) then
        call fail("error does not name std_dev: " // fc_detail_field(detail))
      end if
    end do
    st = fc_flow_area(fc_rectangle(fc_exact(3.0_c_double)), measured(-1.0_c_double, 0.0_c_double), out, detail)
    if (st == FC_OK) call fail("negative depth accepted")
    if (index(fc_detail_field(detail), "std_dev") /= 0) call fail("nominal failure names std_dev")
  end subroutine check_bad_deviations

  subroutine check_near_limit()
    type(fc_measured_out) :: out
    type(fc_error_detail) :: detail
    ! a depth of 0.05 with deviation 0.04 has a two-deviation interval below zero
    if (fc_flow_area(fc_rectangle(fc_exact(3.0_c_double)), measured(0.05_c_double, 0.04_c_double), out, detail) /= FC_OK) then
      call fail("near-limit call must succeed")
      return
    end if
    if (index(fc_note_text(out), "near_limit") == 0) call fail("no near_limit note: " // fc_note_text(out))
    if (index(fc_note_text(out), "depth") == 0) call fail("note does not name depth: " // fc_note_text(out))
    if (.not. out%std_dev > 0.0_c_double) call fail("no deviation with the note")
  end subroutine check_near_limit

  subroutine check_plain_calls()
    type(fc_error_detail) :: detail
    real(c_double) :: area
    if (fc_flow_area(fc_rectangle(3.0_c_double), 1.0_c_double, area, detail) /= FC_OK) call fail("plain call")
    if (area /= 3.0_c_double) call fail("plain value")
    if (fc_flow_area(fc_circle(1.2_c_double), 1.7999999999999998_c_double, area, detail) == FC_OK) &
      call fail("plain error lost")
  end subroutine check_plain_calls
end program measured_test
