program example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_fluidchannel
  implicit none
  type(fc_section) :: section
  type(fc_error_detail) :: detail
  real(c_double) :: area, discharge
  integer(c_int32_t) :: status

  section = fc_rectangle(3.0_c_double)
  status = fc_flow_area(section, 1.0_c_double, area, detail)
  print '(a,f0.3,a,i0)', "area = ", area, " m^2, status = ", status
  status = fc_manning_discharge(section, 1.0_c_double, 0.03_c_double, 0.001_c_double, 1.0_c_double, &
                                discharge, detail)
  print '(a,f0.6,a,i0)', "discharge = ", discharge, " m^3/s, status = ", status

  status = fc_flow_area(fc_circle(1.2_c_double), 1.7999999999999998_c_double, area, detail)
  print '(a,i0,a,a)', "status = ", status, ", kind = ", fc_error_kind_name(status)
  print '(a,a,a,a)', "argument ", fc_detail_field(detail), ": ", fc_detail_reason(detail)
end program example
