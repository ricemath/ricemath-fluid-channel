"""Run the C documentation example through the Python API."""

import sys

import ricemath_fluid_channel as channel

trap = channel.Section(bottom_width=2, side_slope=1.5, kind=channel.SectionKind.TRAPEZOIDAL)
critical = channel.Section(width=2)
rectangle = channel.Section(width=3)
culvert = channel.Culvert(diameter=1.2, length=30, n=0.013, entrance_loss=0.5)

sys.stdout.write(f"flow_area: {channel.flow_area(trap, 1):.15g}\n")
sys.stdout.write(f"critical_depth: {channel.critical_depth(critical, 8, 8):.15g}\n")
sys.stdout.write(f"normal_depth: {channel.normal_depth(rectangle, 1, 0.013, 0.001, 1):.15g}\n")
sys.stdout.write(
    "standard_step_depth: "
    f"{channel.standard_step_depth(rectangle, 1, 0.013, 0.001, 1, 9.80665, 1, 10):.15g}\n"
)
sys.stdout.write(
    f"culvert_full_flow_loss: {channel.culvert_full_flow_loss(culvert, 2, 1, 9.81):.15g}\n"
)
sys.stdout.write(f"flow_area_f32: {channel.flow_area_f32(trap, 1):.6g}\n")
try:
    channel.standard_step_depth(rectangle, 1, 0.013, 0.001, 1, 9.80665, 1, -10)
except channel.FluidChannelError as error:
    sys.stdout.write(
        f"standard_step_depth error: code={error.status} kind={error.kind} "
        f"{error.kind_name} position={error.position} field={error.name}\n"
    )
