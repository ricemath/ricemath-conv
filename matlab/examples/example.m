% Typical real-valued calls through the MEX gateway.
% Copyright (c) 2026 Kevin J. Rice

fprintf('version %s\n', ricemath.conv.version());
x = [1, 2, 3, 4];
k = [0.5, 0.25];
y = ricemath.conv.convolve(x, k, 0);
fprintf('convolve:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.fftconvolve(x, k, 1);
fprintf('fftconvolve same:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.circular_correlate(x, k);
fprintf('circular_correlate:');
fprintf(' %.12g', y);
fprintf('\n');
y = ricemath.conv.direct_fir(single(x), single(k));
fprintf('direct_fir single:');
fprintf(' %.12g', y);
fprintf('\n');
[result, err] = ricemath.conv.output_len(2, 1, 9);
assert(isempty(result));
fprintf('output_len status %.12g: %s\n', err.status, err.message);
