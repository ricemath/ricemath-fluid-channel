% EXAMPLE Compute channel geometry, flow, energy, and a weir discharge in SI units.
% Copyright (c) 2026 Kevin J. Rice
section = struct('kind', 0, 'width', 3);
area = ricemath.fluidchannel.flow_area(section, 1);
flow = ricemath.fluidchannel.manning_discharge(section, 1, 0.03, 0.001, 1);
froude = ricemath.fluidchannel.froude_number(section, 1, flow, 9.81);
energy = ricemath.fluidchannel.specific_energy(section, 1, flow, 9.81);
weir = ricemath.fluidchannel.rectangular_weir_discharge(2, 0.5, 0.62, 9.81);
[unused, err] = ricemath.fluidchannel.flow_area(section, -1);
fprintf('Area: %.12g m^2\n', area);
fprintf('Manning discharge: %.12g m^3/s\n', flow);
fprintf('Froude number: %.12g\n', froude);
fprintf('Specific energy: %.12g m\n', energy);
fprintf('Weir discharge: %.12g m^3/s\n', weir);
fprintf('Error: %s, field=%s, status=%.12g\n', err.kind_name, err.field, err.status);
