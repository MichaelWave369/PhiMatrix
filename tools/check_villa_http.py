#!/usr/bin/env python3
"""Offline, cross-platform smoke test for the real native HTTP instrument."""
import json
import math
import pathlib
import socket
import subprocess
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]

def main():
    executable = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / 'target' / 'debug' / ('villa_web.exe' if sys.platform == 'win32' else 'villa_web')
    with socket.socket() as probe:
        probe.bind(('127.0.0.1', 0))
        port = probe.getsockname()[1]
    process = subprocess.Popen([str(executable.resolve()), str(port)], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    checks = []
    try:
        assert process.stdout.readline().startswith('Villa Engine instrument:'), 'Server failed to start'
        base = f'http://127.0.0.1:{port}'
        def fetch(path):
            with urllib.request.urlopen(base + path, timeout=5) as response:
                return response.read(), response.headers
        for path, mime in [('/', 'text/html'), ('/app.js', 'text/javascript'), ('/style.css', 'text/css'), ('/sources.json', 'application/json'), ('/assets/villa-terrestrial-1858.jpg', 'image/jpeg'), ('/assets/villa-celestial-1858.jpg', 'image/jpeg')]:
            body, headers = fetch(path)
            assert len(body) > 100 and headers['Content-Type'].startswith(mime), path
            assert 'frame-ancestors' in headers['Content-Security-Policy']
            checks.append(path)
        query = '/api/instrument?epoch=2461376&tick=-30&rate=3600&lat=69.6492&lon=18.9553&dt=69.2&projection=1&ra=0&dec=0'
        first, _ = fetch(query)
        second, _ = fetch(query)
        assert first == second, 'Identical clock state must replay byte-for-byte on this runtime'
        data = json.loads(first)
        assert data['schema'] == 'phimatrix.villa.snapshot/1'
        assert data['clock']['tick'] == -30
        assert math.isclose(data['ut1_jd'], 2461376 - 30 * 3600 / 5 / 86400, abs_tol=1e-9)
        assert data['events']['state'] == 'AlwaysBelow'
        assert len(data['view']['coast']) == 134
        assert len(data['view']['illumination']) > 1700
        assert data['planetary']['available'] and len(data['planetary']['bodies']) == 8
        assert len(data['seasonal_events']) == 4
        assert data['mechanical']['classification'] == 'MODERN_REFERENCE'
        assert not data['mechanical']['historical_gearing_reconstructed']
        assert math.isclose(data['mechanical']['mean_hour_deg'] / 15, data['sun']['mean_solar_hours'], abs_tol=1e-8)
        assert not data['celestial']['available'], 'Missing catalog must not fabricate stars'
        later, _ = fetch('/api/instrument?epoch=2488070&dt=69.2')
        assert not json.loads(later)['planetary']['available']
        checks.append('deterministic native snapshot, rational reverse clock and polar night')
        wave_bytes, _ = fetch('/api/fluidale?cells=64&cfl=1&steps=64')
        assert wave_bytes == fetch('/api/fluidale?cells=64&cfl=1&steps=64')[0]
        wave = json.loads(wave_bytes)
        assert wave['classification'] == 'MANUFACTURED_TEST'
        assert wave['l2_u_error'] < 1e-12 and len(wave['samples']) == 64
        for x, u, b, exact in wave['samples']:
            expected = .1 * math.sin(2 * math.pi * x)
            assert math.isclose(u, expected, abs_tol=2e-12)
            assert math.isclose(b, expected, abs_tol=2e-12)
            assert math.isclose(exact, expected, abs_tol=2e-12)
        errors = []
        for n in (32, 64, 128):
            result = json.loads(fetch(f'/api/fluidale?cells={n}&cfl=0.5&steps={n//2}')[0])
            errors.append(result['l2_u_error'])
            assert result['energy'] < result['initial_energy']
            assert abs(result['mean_u']) < 1e-12 and abs(result['mean_b']) < 1e-12
        assert errors[0] / errors[1] > 1.8 and errors[1] / errors[2] > 1.8
        checks.append('native manufactured MHD periodic solution, conservation diagnostics, numerical diffusion and first-order convergence')

        for query in ['/api/instrument?lat=NaN', '/api/instrument?lon=181', '/api/instrument?lat=1&lat=2', '/api/instrument?tick=1000000001', '/api/instrument?dt=%GG', '/api/instrument?epoch=2000000', '/api/fluidale?cells=4096', '/api/fluidale?cfl=NaN', '/api/fluidale?steps=1025', '/api/fluidale?cells=64&cells=32']:
            try:
                fetch(query)
                raise AssertionError('Invalid input accepted: ' + query)
            except urllib.error.HTTPError as error:
                assert error.code == 400
        checks.append('invalid / nonfinite / duplicate / out-of-range inputs rejected')
        for path in ['/etc/passwd', '/../Cargo.toml']:
            try:
                fetch(path)
                raise AssertionError('Unexpected file served')
            except urllib.error.HTTPError as error:
                assert error.code == 404
        print(json.dumps({'checks': checks, 'passed': True}))
    finally:
        process.terminate()
        try:
            process.communicate(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.communicate()

if __name__ == '__main__':
    main()
