#!/usr/bin/env python3
# coding: utf-8
#   Copyright 2026 hidenorly
#
#   Licensed under the Apache License, Version 2.0 (the "License");
#   you may not use this file except in compliance with the License.
#   You may obtain a copy of the License at
#
#       http://www.apache.org/licenses/LICENSE-2.0
#
#   Unless required by applicable law or agreed to in writing, software
#   distributed under the License is distributed on an "AS IS" BASIS,
#   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
#   See the License for the specific language governing permissions and
#   limitations under the License.

import unittest
import math
from unit_conversion import Speed,Temperature,Mass,Distance,Pressure,Power,Torque,Angle,Efficiency,EvEfficiency,Volume,Time,Acceleration


class TestSpeed(unittest.TestCase):
    def test_conversion(self):
        # test conversion km/h -> mph
        s1 = Speed.from_kmh(60.0)
        self.assertAlmostEqual(s1.to_kmh, 60.0, places=3)
        self.assertAlmostEqual(s1.to_mph, 37.2823, places=3)
        self.assertAlmostEqual(s1.to_ms, 16.6666, places=3)

        # test conversion mph -> km/h
        s2 = Speed.from_mph(60.0)
        self.assertAlmostEqual(s2.to_mph, 60.0, places=3)
        self.assertAlmostEqual(s2.to_kmh, 96.5606, places=3)

        # test zero
        s3 = Speed.from_kmh(0.0)
        self.assertEqual(s3.to_mph, 0.0)

        s4 = Speed.from_ms(16.6666)
        self.assertAlmostEqual(s4.to_kmh, 60.0, places=3)
        self.assertAlmostEqual(s4.to_mph, 37.2823, places=3)
        self.assertAlmostEqual(s4.to_ms, 16.6666, places=3)

        # test identicality
        original = 120.5
        s4 = Speed.from_kmh(original)
        self.assertAlmostEqual(s4.to_kmh, original, places=3)

        # test output stream / repr
        self.assertTrue(str(s1) != "")
        self.assertEqual(repr(s1), str(s1))

    def test_comparison(self):
        s1 = Speed.from_ms(10.0)
        s2 = Speed.from_kmh(72.0)  # 20 m/s
        s3 = Speed.from_ms(10.0)

        self.assertTrue(s1 < s2)
        self.assertTrue(s1 <= s2)
        self.assertTrue(s2 > s1)
        self.assertTrue(s2 >= s1)
        self.assertEqual(s1, s3)
        self.assertNotEqual(s1, s2)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Speed.from_kmh(float('nan'))
        with self.assertRaises(ValueError):
            Speed.from_mph(float('inf'))
        with self.assertRaises(ValueError):
            Speed.from_ms(float('-inf'))


class TestTemperature(unittest.TestCase):
    def test_conversion(self):
        # 32 F -> 0 C
        t1 = Temperature.from_fahrenheit(32.0)
        self.assertAlmostEqual(t1.to_fahrenheit, 32.0, places=3)
        self.assertAlmostEqual(t1.to_celsius, 0.0, places=3)

        # 100 C -> 212 F
        t2 = Temperature.from_celsius(100.0)
        self.assertAlmostEqual(t2.to_celsius, 100.0, places=3)
        self.assertAlmostEqual(t2.to_fahrenheit, 212.0, places=3)

        # 0 C -> 273.15 K
        t3 = Temperature.from_celsius(0.0)
        self.assertAlmostEqual(t3.to_celsius, 0.0, places=3)
        self.assertEqual(t3.to_kelvin, 273.15)

        # 273.15 K -> 0 C
        t4 = Temperature.from_kelvin(273.15)
        self.assertEqual(t4.to_kelvin, 273.15)
        self.assertAlmostEqual(t4.to_celsius, 0.0, places=3)

        self.assertTrue(str(t1) != "")
        self.assertEqual(repr(t1), str(t1))

    def test_comparison(self):
        t1 = Temperature.from_celsius(0.0)
        t2 = Temperature.from_celsius(100.0)
        t3 = Temperature.from_fahrenheit(32.0)

        self.assertTrue(t1 < t2)
        self.assertTrue(t1 <= t2)
        self.assertTrue(t2 > t1)
        self.assertTrue(t2 >= t1)
        self.assertEqual(t1, t3)
        self.assertNotEqual(t1, t2)

    def test_temperature_add_sub(self):
        temperature = Temperature.from_celsius(20.0)

        result = temperature + Temperature.from_celsius(0.5)
        self.assertAlmostEqual(result.to_celsius, 20.5, places=3)

        # Addition using a value created in another unit.
        result_with_fahrenheit = (
            temperature + Temperature.from_fahrenheit(32.9)
        )
        self.assertAlmostEqual(
            result_with_fahrenheit.to_celsius, 20.5, places=3
        )

        result = temperature - Temperature.from_celsius(0.5)
        self.assertAlmostEqual(result.to_celsius, 19.5, places=3)

        # Negative Celsius values are valid temperatures.
        negative = temperature - Temperature.from_celsius(30.0)
        self.assertAlmostEqual(negative.to_celsius, -10.0, places=3)

    def test_temperature_add_rejects_non_finite_result(self):
        large = Temperature.from_celsius(1.0e308)

        with self.assertRaises((ValueError, ArithmeticError)):
            _ = large + large

    def test_temperature_subtract_rejects_below_absolute_zero(self):
        absolute_zero = Temperature.from_celsius(-273.15)

        with self.assertRaises((ValueError, ArithmeticError)):
            _ = absolute_zero - Temperature.from_celsius(0.5)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Temperature.from_kelvin(-1)

        with self.assertRaises(ValueError):
            Temperature.from_celsius(-273.16)

        with self.assertRaises(ValueError):
            Temperature.from_kelvin(-0.1)

        with self.assertRaises(ValueError):
            Temperature.from_celsius(float('nan'))

        with self.assertRaises(ValueError):
            Temperature.from_celsius(float('inf'))

        with self.assertRaises(ValueError):
            Temperature.from_fahrenheit(-500.0)

        with self.assertRaises(ValueError):
            Temperature.from_fahrenheit(float('nan'))

        with self.assertRaises(ValueError):
            Temperature.from_kelvin(float('inf'))

        t = Temperature.from_fahrenheit(-459.67) # Absolute Zero
        self.assertAlmostEqual(t.to_celsius, -273.15, places=3)


class TestMass(unittest.TestCase):
    def test_conversion(self):
        # 1000g -> 1kg
        self.assertEqual(Mass.from_gram(1000.0).to_kg, 1.0)

        # 1lb -> 0.45359kg
        self.assertAlmostEqual(Mass.from_lb(1.0).to_kg, 0.453592, places=6)

        # 1kg -> 2.20462lb
        self.assertAlmostEqual(Mass.from_kg(1.0).to_lb, 2.20462, places=5)

        # 1lb -> 16oz
        self.assertAlmostEqual(Mass.from_lb(1.0).to_oz, 16.0, places=6)

        w1 = Mass.from_kg(1.0)
        self.assertEqual(w1.to_kg, 1.0)

        w2 = Mass.from_gram(1000.0)
        self.assertEqual(w2.to_gram, 1000.0)

        w3 = Mass.from_lb(8.0)
        self.assertEqual(w3.to_lb, 8.0)

        w4 = Mass.from_oz(8.0)
        self.assertEqual(w4.to_oz, 8.0)

        self.assertTrue(str(w1) != "")
        self.assertEqual(repr(w1), str(w1))

    def test_comparison(self):
        m1 = Mass.from_kg(1.0)
        m2 = Mass.from_gram(2000.0)
        m3 = Mass.from_lb(1.0)

        self.assertTrue(m1 < m2)
        self.assertTrue(m1 <= m2)
        self.assertTrue(m2 > m1)
        self.assertTrue(m2 >= m1)
        self.assertNotEqual(m1, m2)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Mass.from_kg(-1.0)
        with self.assertRaises(ValueError):
            Mass.from_gram(float('nan'))
        with self.assertRaises(ValueError):
            Mass.from_lb(float('inf'))
        with self.assertRaises(ValueError):
            Mass.from_oz(float('-inf'))
        with self.assertRaises(ValueError):
            Mass.from_gram(-1.0)
        with self.assertRaises(ValueError):
            Mass.from_lb(-1.0)
        with self.assertRaises(ValueError):
            Mass.from_oz(-1.0)


class TestDistance(unittest.TestCase):
    def test_conversion(self):
        # 1.0 km -> 1000.0 m
        self.assertEqual(Distance.from_km(1.0).to_meters, 1000.0)

        # 1.0 mile -> 1.609344 km
        d_mile = Distance.from_mile(1.0)
        self.assertAlmostEqual(d_mile.to_km, 1.609344, places=6)

        # 1.0 ft -> 12.0 inch
        d_ft = Distance.from_feet(1.0)
        self.assertAlmostEqual(d_ft.to_inch, 12.0, places=6)

        # 100.0 inch -> 2.54 m
        d_in = Distance.from_inch(100.0)
        self.assertAlmostEqual(d_in.to_meters, 2.54, places=6)

        d1 = Distance.from_meters(1000.0)
        self.assertEqual(d1.to_meters, 1000.0)

        d2 = Distance.from_km(1.0)
        self.assertEqual(d2.to_km, 1.0)

        d3 = Distance.from_mile(1.0)
        self.assertEqual(d3.to_mile, 1.0)

        d4 = Distance.from_feet(10.0)
        self.assertEqual(d4.to_feet, 10.0)

        d5 = Distance.from_inch(16.0)
        self.assertEqual(d5.to_inch, 16.0)

        self.assertTrue(str(d1) != "")
        self.assertEqual(repr(d1), str(d1))

    def test_comparison(self):
        d1 = Distance.from_meters(10.0)
        d2 = Distance.from_meters(20.0)
        d3 = Distance.from_cm(1000.0) if hasattr(Distance, "from_cm") else Distance.from_meters(10.0)

        self.assertTrue(d1 < d2)
        self.assertTrue(d1 <= d2)
        self.assertTrue(d2 > d1)
        self.assertTrue(d2 >= d1)
        self.assertEqual(d1, d3)
        self.assertNotEqual(d1, d2)

    def test_guards(self):
        d6 = Distance.from_mm(1000.0)
        self.assertEqual(d6.to_meters, 1.0)

        with self.assertRaises(ValueError):
            Distance.from_mm(-1.0)
        with self.assertRaises(ValueError):
            Distance.from_meters(float('nan'))
        with self.assertRaises(ValueError):
            Distance.from_mile(float('inf'))
        with self.assertRaises(ValueError):
            Distance.from_km(-1.0)
        with self.assertRaises(ValueError):
            Distance.from_feet(float('nan'))
        with self.assertRaises(ValueError):
            Distance.from_inch(float('-inf'))


class TestPressure(unittest.TestCase):
    def test_conversion(self):
        p_bar = Pressure.from_bar(2.5)
        self.assertAlmostEqual(p_bar.to_bar, 2.5, places=3)
        self.assertAlmostEqual(p_bar.to_kpa, 250.0, places=3)

        p_kpa = Pressure.from_kpa(250.0)
        self.assertAlmostEqual(p_kpa.to_kpa, 250.0, places=3)
        self.assertAlmostEqual(p_kpa.to_psi, 36.2594, places=3)

        p_psi = Pressure.from_psi(36.2594)
        self.assertAlmostEqual(p_psi.to_psi, 36.2594, places=3)
        self.assertAlmostEqual(p_psi.to_kpa, 250.0, places=3)

        self.assertTrue(str(p_bar) != "")
        self.assertEqual(repr(p_bar), str(p_bar))

    def test_comparison(self):
        p1 = Pressure.from_kpa(100.0)
        p2 = Pressure.from_bar(2.0)
        p3 = Pressure.from_psi(14.5038)

        self.assertTrue(p1 < p2)
        self.assertTrue(p1 <= p2)
        self.assertTrue(p2 > p1)
        self.assertTrue(p2 >= p1)
        self.assertAlmostEqual(p3.to_kpa, p1.to_kpa, places=3)
        self.assertNotEqual(p1, p2)

    def test_arithmetic(self):
        p1 = Pressure.from_kpa(200.0)
        p2 = Pressure.from_bar(1.0)

        self.assertAlmostEqual((p1 + p2).to_kpa, 300.0, places=6)
        self.assertAlmostEqual((p1 - p2).to_kpa, 100.0, places=6)

        self.assertAlmostEqual((p1 * 2.0).to_kpa, 400.0, places=6)
        self.assertAlmostEqual((2.0 * p1).to_kpa, 400.0, places=6)
        self.assertAlmostEqual((p1 / 2.0).to_kpa, 100.0, places=6)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Pressure.from_bar(-1.0)
        with self.assertRaises(ValueError):
            Pressure.from_kpa(float('nan'))
        with self.assertRaises(ValueError):
            Pressure.from_psi(float('inf'))
        with self.assertRaises(ValueError):
            Pressure.from_kpa(-1.0)
        with self.assertRaises(ValueError):
            Pressure.from_psi(-1.0)
        with self.assertRaises(ValueError):
            Pressure.from_bar(float('inf'))


class TestPower(unittest.TestCase):
    def test_matrix(self):
        p = Power.from_hp(200)
        self.assertAlmostEqual(p.to_kw, 149.139, places=2)
        self.assertAlmostEqual(p.to_ps, 202.774, places=2)
        self.assertAlmostEqual(p.to_hp, 200.0, places=2)

        self.assertTrue(str(p) != "")
        self.assertEqual(repr(p), str(p))

    def test_comparison(self):
        p1 = Power.from_kw(100.0)
        p2 = Power.from_kw(200.0)
        p3 = Power.from_hp(100.0)

        self.assertTrue(p1 < p2)
        self.assertTrue(p1 <= p2)
        self.assertTrue(p2 > p1)
        self.assertTrue(p2 >= p1)
        self.assertAlmostEqual(p3.to_kw, 74.569987, places=5)
        self.assertNotEqual(p1, p2)

    def test_arithmetic(self):
        p1 = Power.from_kw(200.0)
        p2 = Power.from_kw(100.0)

        self.assertAlmostEqual((p1 + p2).to_kw, 300.0, places=6)
        self.assertAlmostEqual((p1 - p2).to_kw, 100.0, places=6)

        self.assertAlmostEqual((p1 * 2.0).to_kw, 400.0, places=6)
        self.assertAlmostEqual((2.0 * p1).to_kw, 400.0, places=6)
        self.assertAlmostEqual((p1 / 2.0).to_kw, 100.0, places=6)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Power.from_kw(float('nan'))
        with self.assertRaises(ValueError):
            Power.from_ps(float('nan'))
        with self.assertRaises(ValueError):
            Power.from_hp(float('nan'))

        self.assertAlmostEqual(Power.from_kw(-0.00001).to_kw, -0.00001, places=9)

        with self.assertRaises(ValueError):
            Power.from_kw(float('inf'))
        with self.assertRaises(ValueError):
            Power.from_ps(float('inf'))
        with self.assertRaises(ValueError):
            Power.from_hp(float('inf'))

        with self.assertRaises(ValueError):
            Power.from_kw(float('-inf'))
        with self.assertRaises(ValueError):
            Power.from_ps(float('-inf'))
        with self.assertRaises(ValueError):
            Power.from_hp(float('-inf'))
        self.assertLess(Power.from_ps(-1.0).to_kw, 0.0)
        self.assertLess(Power.from_hp(-1.0).to_kw, 0.0)


class TestTorque(unittest.TestCase):
    def test_conversion(self):
        t = Torque.from_kgfm(1.0)
        self.assertAlmostEqual(t.to_kgfm, 1.0, places=5)
        self.assertAlmostEqual(t.to_nm, 9.80665, places=5)
        self.assertAlmostEqual(t.to_lbft, 7.233014, places=5)

        t2 = Torque.from_nm(9.80665)
        self.assertAlmostEqual(t2.to_nm, 9.80665, places=5)
        self.assertAlmostEqual(t2.to_kgfm, 1.0, places=5)
        self.assertAlmostEqual(t2.to_lbft, 7.233014, places=5)

        t3 = Torque.from_lbft(7.233014)
        self.assertAlmostEqual(t3.to_lbft, 7.233014, places=5)
        self.assertAlmostEqual(t3.to_nm, 9.80665, places=5)
        self.assertAlmostEqual(t3.to_kgfm, 1.0, places=5)

        self.assertTrue(str(t) != "")
        self.assertEqual(repr(t), str(t))

    def test_comparison(self):
        t1 = Torque.from_nm(10.0)
        t2 = Torque.from_nm(20.0)
        t3 = Torque.from_kgfm(10.0 / 9.80665)

        self.assertTrue(t1 < t2)
        self.assertTrue(t1 <= t2)
        self.assertTrue(t2 > t1)
        self.assertTrue(t2 >= t1)
        self.assertAlmostEqual(t3.to_nm, t1.to_nm, places=6)
        self.assertEqual(t1, t3)
        self.assertNotEqual(t1, t2)

    def test_arithmetic(self):
        t1 = Torque.from_nm(20.0)
        t2 = Torque.from_kgfm(1.0)

        self.assertAlmostEqual((t1 + t2).to_nm, 29.80665, places=6)
        self.assertAlmostEqual((t1 - t2).to_nm, 10.19335, places=6)

        self.assertAlmostEqual((t1 * 2.0).to_nm, 40.0, places=6)
        self.assertAlmostEqual((2.0 * t1).to_nm, 40.0, places=6)
        self.assertAlmostEqual((t1 / 2.0).to_nm, 10.0, places=6)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Torque.from_nm(float('nan'))
        self.assertAlmostEqual(Torque.from_nm(-1.0).to_nm, -1.0, places=9)
        with self.assertRaises(ValueError):
            Torque.from_kgfm(float('nan'))
        with self.assertRaises(ValueError):
            Torque.from_lbft(float('nan'))

        with self.assertRaises(ValueError):
            Torque.from_nm(float('inf'))
        with self.assertRaises(ValueError):
            Torque.from_kgfm(float('inf'))
        with self.assertRaises(ValueError):
            Torque.from_lbft(float('inf'))

        with self.assertRaises(ValueError):
            Torque.from_nm(float('-inf'))
        with self.assertRaises(ValueError):
            Torque.from_kgfm(float('-inf'))
        with self.assertRaises(ValueError):
            Torque.from_lbft(float('-inf'))
        self.assertLess(Torque.from_kgfm(-1.0).to_nm, 0.0)
        self.assertLess(Torque.from_lbft(-1.0).to_nm, 0.0)


class TestAngle(unittest.TestCase):
    def test_conversion(self):
        a = Angle.from_degrees(180.0)
        self.assertAlmostEqual(a.to_degrees, 180.0, places=6)
        self.assertAlmostEqual(a.to_radians, math.pi, places=6)

        a2 = Angle.from_radians(math.pi / 2)
        self.assertAlmostEqual(a2.to_radians, math.pi / 2, places=6)
        self.assertAlmostEqual(a2.to_degrees, 90.0, places=6)

        self.assertTrue(str(a) != "")
        self.assertEqual(repr(a), str(a))

    def test_comparison(self):
        a1 = Angle.from_degrees(90.0)
        a2 = Angle.from_degrees(180.0)
        a3 = Angle.from_radians(math.pi / 2.0)

        self.assertTrue(a1 < a2)
        self.assertTrue(a1 <= a2)
        self.assertTrue(a2 > a1)
        self.assertTrue(a2 >= a1)
        self.assertEqual(a1, a3)
        self.assertNotEqual(a1, a2)

    def test_arithmetic(self):
        a1 = Angle.from_degrees(180.0)
        a2 = Angle.from_degrees(90.0)

        self.assertAlmostEqual((a1 + a2).to_degrees, 270.0, places=6)
        self.assertAlmostEqual((a1 - a2).to_degrees, 90.0, places=6)

        self.assertAlmostEqual((a1 * 2.0).to_degrees, 360.0, places=6)
        self.assertAlmostEqual((2.0 * a1).to_degrees, 360.0, places=6)
        self.assertAlmostEqual((a1 / 2.0).to_degrees, 90.0, places=6)

    def test_normalization(self):
        # Test normalize degrees (e.g. 450° -> 90°, -90° -> 270°)
        a_deg1 = Angle.from_degrees(450.0).normalize_degrees()
        self.assertAlmostEqual(a_deg1.to_degrees, 90.0, places=6)

        a_deg2 = Angle.from_degrees(-90.0).normalize_degrees()
        self.assertAlmostEqual(a_deg2.to_degrees, 270.0, places=6)

        # Test normalize radians (e.g. 3 * pi -> pi, -pi/2 -> 3*pi/2)
        a_rad1 = Angle.from_radians(3.0 * math.pi).normalize_radians()
        self.assertAlmostEqual(a_rad1.to_radians, math.pi, places=6)

        a_rad2 = Angle.from_radians(-math.pi / 2.0).normalize_radians()
        self.assertAlmostEqual(a_rad2.to_radians, 1.5 * math.pi, places=6)

        # Test normalize signed degrees (e.g. 270° -> -90°, -200° -> 160°)
        a_sdeg1 = Angle.from_degrees(270.0).normalize_signed_degrees()
        self.assertAlmostEqual(a_sdeg1.to_degrees, -90.0, places=6)

        a_sdeg2 = Angle.from_degrees(-200.0).normalize_signed_degrees()
        self.assertAlmostEqual(a_sdeg2.to_degrees, 160.0, places=6)

        # Test normalize signed radians (e.g. 1.5 * pi -> -0.5 * pi)
        a_srad1 = Angle.from_radians(1.5 * math.pi).normalize_signed_radians()
        self.assertAlmostEqual(a_srad1.to_radians, -0.5 * math.pi, places=6)

        a_srad2 = Angle.from_radians(-1.5 * math.pi).normalize_signed_radians()
        self.assertAlmostEqual(a_srad2.to_radians, 0.5 * math.pi, places=6)

        # Backward compatibility aliases
        self.assertAlmostEqual(Angle.from_degrees(-90.0).normalized().to_degrees, 270.0, places=6)
        self.assertAlmostEqual(Angle.from_degrees(270.0).normalized_signed().to_degrees, -90.0, places=6)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Angle.from_radians(float('nan'))
        with self.assertRaises(ValueError):
            Angle.from_degrees(float('inf'))
        with self.assertRaises(ValueError):
            Angle.from_degrees(float('nan'))
        with self.assertRaises(ValueError):
            Angle.from_radians(float('inf'))


class TestEfficiency(unittest.TestCase):
    def test_conversion(self):
        e = Efficiency.from_l100km(10.0)
        self.assertEqual(e.to_l100km, 10.0)
        self.assertEqual(e.to_kml, 10.0)
        self.assertAlmostEqual(e.to_mpg, 23.5215, places=3)

        e2 = Efficiency.from_mpg(23.5215)
        self.assertAlmostEqual(e2.to_mpg, 23.5215, places=3)
        self.assertAlmostEqual(e2.to_kml, 10.0, delta=0.0001)
        self.assertAlmostEqual(e2.to_l100km, 10.0, delta=0.0001)

        self.assertTrue(str(e) != "")
        self.assertEqual(repr(e), str(e))

    def test_comparison(self):
        e1 = Efficiency.from_kml(10.0)
        e2 = Efficiency.from_kml(20.0)
        e3 = Efficiency.from_l100km(10.0)

        self.assertTrue(e1 < e2)
        self.assertTrue(e1 <= e2)
        self.assertTrue(e2 > e1)
        self.assertTrue(e2 >= e1)
        self.assertEqual(e1, e3)
        self.assertNotEqual(e1, e2)

    def test_arithmetic(self):
        e1 = Efficiency.from_kml(20.0)
        e2 = Efficiency.from_kml(10.0)

        self.assertAlmostEqual((e1 + e2).to_kml, 30.0, places=6)
        self.assertAlmostEqual((e1 - e2).to_kml, 10.0, places=6)

        self.assertAlmostEqual((e1 * 2.0).to_kml, 40.0, places=6)
        self.assertAlmostEqual((2.0 * e1).to_kml, 40.0, places=6)
        self.assertAlmostEqual((e1 / 2.0).to_kml, 10.0, places=6)

        self.assertAlmostEqual(e1 / e2, 2.0, places=6)

    def test_invalid_values(self):
        with self.assertRaises(ValueError):
            Efficiency.from_kml(0.0)
        with self.assertRaises(ValueError):
            Efficiency.from_l100km(0.0)
        with self.assertRaises(ValueError):
            Efficiency.from_mpg(0.0)

        with self.assertRaises(ValueError):
            Efficiency.from_kml(float('nan'))
        with self.assertRaises(ValueError):
            Efficiency.from_l100km(float('nan'))
        with self.assertRaises(ValueError):
            Efficiency.from_mpg(float('nan'))
        with self.assertRaises(ValueError):
            Efficiency.from_kml(float('inf'))
        with self.assertRaises(ValueError):
            Efficiency.from_kml(-1.0)
        with self.assertRaises(ValueError):
            Efficiency.from_l100km(-1.0)
        with self.assertRaises(ValueError):
            Efficiency.from_mpg(-1.0)
        with self.assertRaises(ValueError):
            Efficiency.from_l100km(float('inf'))
        with self.assertRaises(ValueError):
            Efficiency.from_mpg(float('inf'))


class TestEvEfficiency(unittest.TestCase):
    def test_from_km_per_kwh_all_to(self):
        e = EvEfficiency.from_km_per_kwh(6.0)
        self.assertEqual(e.to_km_per_kwh, 6.0)
        self.assertAlmostEqual(e.to_wh_per_km, 166.666, places=2)
        self.assertAlmostEqual(e.to_kwh_per_100km, 16.666, places=2)
        self.assertAlmostEqual(e.to_miles_per_kwh, 3.728, delta=0.001)

        self.assertTrue(str(e) != "")
        self.assertEqual(repr(e), str(e))

    def test_from_wh_per_km_all_to(self):
        e = EvEfficiency.from_wh_per_km(200.0)
        self.assertAlmostEqual(e.to_km_per_kwh, 5.0, delta=0.001)
        self.assertAlmostEqual(e.to_wh_per_km, 200.0, delta=0.001)
        self.assertAlmostEqual(e.to_kwh_per_100km, 20.0, delta=0.001)
        self.assertAlmostEqual(e.to_miles_per_kwh, 3.106, delta=0.01)

    def test_from_kwh_per_100km_all_to(self):
        e = EvEfficiency.from_kwh_per_100km(20.0)
        self.assertAlmostEqual(e.to_km_per_kwh, 5.0, delta=0.001)
        self.assertAlmostEqual(e.to_wh_per_km, 200.0, delta=0.001)
        self.assertAlmostEqual(e.to_kwh_per_100km, 20.0, delta=0.001)
        self.assertAlmostEqual(e.to_miles_per_kwh, 3.106, delta=0.01)

    def test_from_miles_per_kwh_all_to(self):
        e = EvEfficiency.from_miles_per_kwh(1.0)
        self.assertAlmostEqual(e.to_km_per_kwh, 1.609344, delta=1e-6)
        self.assertAlmostEqual(e.to_wh_per_km, 621.371, delta=0.001)
        self.assertAlmostEqual(e.to_kwh_per_100km, 62.137, delta=0.001)
        self.assertEqual(e.to_miles_per_kwh, 1.0)

    def test_comparison(self):
        e1 = EvEfficiency.from_km_per_kwh(5.0)
        e2 = EvEfficiency.from_km_per_kwh(10.0)
        e3 = EvEfficiency.from_kwh_per_100km(20.0)

        self.assertTrue(e1 < e2)
        self.assertTrue(e1 <= e2)
        self.assertTrue(e2 > e1)
        self.assertTrue(e2 >= e1)
        self.assertEqual(e1, e3)
        self.assertNotEqual(e1, e2)

    def test_arithmetic(self):
        e1 = EvEfficiency.from_km_per_kwh(10.0)
        e2 = EvEfficiency.from_km_per_kwh(5.0)

        self.assertAlmostEqual((e1 + e2).to_km_per_kwh, 15.0, places=6)
        self.assertAlmostEqual((e1 - e2).to_km_per_kwh, 5.0, places=6)

        self.assertAlmostEqual((e1 * 2.0).to_km_per_kwh, 20.0, places=6)
        self.assertAlmostEqual((2.0 * e1).to_km_per_kwh, 20.0, places=6)
        self.assertAlmostEqual((e1 / 2.0).to_km_per_kwh, 5.0, places=6)

        self.assertAlmostEqual(e1 / e2, 2.0, places=6)

    def test_invalid_values(self):
        with self.assertRaises(ValueError):
            EvEfficiency.from_wh_per_km(0.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_kwh_per_100km(0.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_km_per_kwh(0.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_miles_per_kwh(0.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_km_per_kwh(float('nan'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_miles_per_kwh(-5.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_wh_per_km(float('inf'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_kwh_per_100km(-1.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_wh_per_km(float('nan'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_kwh_per_100km(float('nan'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_miles_per_kwh(float('nan'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_km_per_kwh(-1.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_wh_per_km(-1.0)
        with self.assertRaises(ValueError):
            EvEfficiency.from_kwh_per_100km(float('inf'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_km_per_kwh(float('inf'))
        with self.assertRaises(ValueError):
            EvEfficiency.from_miles_per_kwh(float('inf'))


class TestVolume(unittest.TestCase):
    def test_volume_coverage(self):
        v1 = Volume.from_liters(1.0)
        self.assertEqual(v1.to_liters, 1.0)
        self.assertEqual(v1.to_ml, 1000.0)
        self.assertAlmostEqual(v1.to_us_gallons, 0.264172, places=6)
        self.assertAlmostEqual(v1.to_imp_gallons, 0.219969, places=6)
        self.assertEqual(repr(v1), "1.0 L")
        self.assertTrue(str(v1) != "")

        v2 = Volume.from_ml(500.0)
        self.assertEqual(v2.to_ml, 500)
        self.assertEqual(v2.to_liters, 0.5)
        self.assertAlmostEqual(v2.to_us_gallons, 0.132086, places=6)
        self.assertAlmostEqual(v2.to_imp_gallons, 0.1099845, places=6)
        self.assertEqual(repr(v2), "0.5 L")

        v3 = Volume.from_us_gallons(10.0)
        self.assertAlmostEqual(v3.to_us_gallons, 10.0, delta=1e-9)
        self.assertAlmostEqual(v3.to_liters, 37.8541, places=4)
        self.assertAlmostEqual(v3.to_ml, 37854.1, places=1)
        self.assertAlmostEqual(v3.to_imp_gallons, 8.32674, places=5)

        v4 = Volume.from_imp_gallons(10.0)
        self.assertAlmostEqual(v4.to_imp_gallons, 10.0, delta=1e-9)
        self.assertAlmostEqual(v4.to_us_gallons, 12.0095, places=4)
        self.assertAlmostEqual(v4.to_liters, 45.4609, places=4)
        self.assertAlmostEqual(v4.to_ml, 45460.9, places=1)

    def test_comparison(self):
        v1 = Volume.from_liters(1.0)
        v2 = Volume.from_liters(2.0)
        v3 = Volume.from_ml(1000.0)

        self.assertTrue(v1 < v2)
        self.assertTrue(v1 <= v2)
        self.assertTrue(v2 > v1)
        self.assertTrue(v2 >= v1)
        self.assertEqual(v1, v3)
        self.assertNotEqual(v1, v2)

    def test_arithmetic(self):
        v1 = Volume.from_liters(2.0)
        v2 = Volume.from_liters(1.0)

        self.assertAlmostEqual((v1 + v2).to_liters, 3.0, places=6)
        self.assertAlmostEqual((v1 - v2).to_liters, 1.0, places=6)

        self.assertAlmostEqual((v1 * 2.0).to_liters, 4.0, places=6)
        self.assertAlmostEqual((2.0 * v1).to_liters, 4.0, places=6)
        self.assertAlmostEqual((v1 / 2.0).to_liters, 1.0, places=6)

        self.assertAlmostEqual(v1 / v2, 2.0, places=6)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Volume.from_liters(-1.0)
        with self.assertRaises(ValueError):
            Volume.from_ml(float('nan'))
        with self.assertRaises(ValueError):
            Volume.from_us_gallons(float('inf'))
        with self.assertRaises(ValueError):
            Volume.from_ml(-1.0)
        with self.assertRaises(ValueError):
            Volume.from_us_gallons(-1.0)
        with self.assertRaises(ValueError):
            Volume.from_imp_gallons(-1.0)
        with self.assertRaises(ValueError):
            Volume.from_liters(float('nan'))
        with self.assertRaises(ValueError):
            Volume.from_liters(float('inf'))
        with self.assertRaises(ValueError):
            Volume.from_ml(float('inf'))
        with self.assertRaises(ValueError):
            Volume.from_us_gallons(float('nan'))
        with self.assertRaises(ValueError):
            Volume.from_imp_gallons(float('nan'))
        with self.assertRaises(ValueError):
            Volume.from_imp_gallons(float('inf'))


class TestTime(unittest.TestCase):
    def test_conversion_matrix(self):
        t = Time.from_hours(1)
        self.assertAlmostEqual(t.to_seconds, 3600)
        self.assertAlmostEqual(t.to_minutes, 60)
        self.assertAlmostEqual(t.to_hours, 1)

        t_s = Time.from_seconds(60.0)
        self.assertAlmostEqual(t_s.to_seconds, 60.0)
        self.assertAlmostEqual(t_s.to_minutes, 1.0)
        self.assertAlmostEqual(t_s.to_hours, 1.0/60.0)

        t_m = Time.from_minutes(1.0)
        self.assertAlmostEqual(t_m.to_seconds, 60.0)
        self.assertAlmostEqual(t_m.to_minutes, 1.0)
        self.assertAlmostEqual(t_m.to_hours, 1.0/60.0)

        t0 = Time.from_hours(0)
        self.assertAlmostEqual(t0.to_seconds, 0)
        self.assertAlmostEqual(t0.to_minutes, 0)
        self.assertAlmostEqual(t0.to_hours, 0)

        self.assertTrue(str(t) != "")
        self.assertEqual(repr(t), str(t))

    def test_comparison(self):
        t1 = Time.from_seconds(10.0)
        t2 = Time.from_seconds(20.0)
        t3 = Time.from_minutes(10.0 / 60.0)

        self.assertTrue(t1 < t2)
        self.assertTrue(t1 <= t2)
        self.assertTrue(t2 > t1)
        self.assertTrue(t2 >= t1)
        self.assertEqual(t1, t3)
        self.assertNotEqual(t1, t2)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Time.from_seconds(float('nan'))
        with self.assertRaises(ValueError):
            Time.from_seconds(-1.0)
        with self.assertRaises(ValueError):
            Time.from_seconds(float('inf'))
        with self.assertRaises(ValueError):
            Time.from_minutes(-1.0)
        with self.assertRaises(ValueError):
            Time.from_minutes(float('nan'))
        with self.assertRaises(ValueError):
            Time.from_minutes(float('inf'))
        with self.assertRaises(ValueError):
            Time.from_hours(-1.0)
        with self.assertRaises(ValueError):
            Time.from_hours(float('nan'))
        with self.assertRaises(ValueError):
            Time.from_hours(float('inf'))


class TestAcceleration(unittest.TestCase):
    def test_calc(self):
        s = Speed.from_ms(10.0)
        t = Time.from_seconds(2.0)
        accel = Acceleration.from_speed_and_time(s, t)
        self.assertEqual(accel.to_ms2, 5.0)
        self.assertTrue(str(accel) != "")
        self.assertEqual(repr(accel), str(accel))

    def test_comparison(self):
        a1 = Acceleration(5.0)
        a2 = Acceleration(10.0)
        a3 = Acceleration.from_speed_and_time(
            Speed.from_ms(10.0),
            Time.from_seconds(2.0)
        )

        self.assertTrue(a1 < a2)
        self.assertTrue(a1 <= a2)
        self.assertTrue(a2 > a1)
        self.assertTrue(a2 >= a1)
        self.assertEqual(a1, a3)
        self.assertNotEqual(a1, a2)

    def test_arithmetic(self):
        a1 = Acceleration(10.0)
        a2 = Acceleration(5.0)

        self.assertEqual((a1 + a2).to_ms2, 15.0)
        self.assertEqual((a1 - a2).to_ms2, 5.0)

        self.assertEqual((a1 * 2.0).to_ms2, 20.0)
        self.assertEqual((2.0 * a1).to_ms2, 20.0)
        self.assertEqual((a1 / 2.0).to_ms2, 5.0)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Acceleration(float('nan'))
        with self.assertRaises(ValueError):
            Acceleration(float('inf'))
        with self.assertRaises(ValueError):
            Acceleration.from_speed_and_time(Speed.from_ms(10.0), Time.from_seconds(0.0))
        with self.assertRaises(ValueError):
            Acceleration.from_speed_and_time(Speed.from_ms(float('nan')), Time.from_seconds(1.0))
        with self.assertRaises(ValueError):
            Acceleration.from_speed_and_time(Speed.from_ms(1.0), Time.from_seconds(float('nan')))


class TestOperation(unittest.TestCase):
    def test_speed_mul_time(self):
        d = Speed.from_ms(10.0) * Time.from_seconds(5.0)
        self.assertEqual(d.to_meters, 50.0)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) * Time.from_seconds(-1.0)
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) * Time.from_seconds(float('nan'))
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) * Time.from_seconds(float('inf'))

    def test_speed_add_sub(self):
        v1 = Speed.from_ms(20.0)
        v2 = Speed.from_ms(10.0)

        v_add = v1 + v2
        self.assertEqual(v_add.to_ms, 30.0)

        dv = v1 - v2
        self.assertEqual(dv.to_ms, 10.0)

        # Sign policy: Speed is non-negative, so a subtraction whose
        # result would be negative is an error (same as all other
        # language implementations), not a negative Speed.
        with self.assertRaises(ValueError):
            v2 - v1

    def test_distance_arithmetic(self):
        d1 = Distance.from_meters(50.0)
        d2 = Distance.from_meters(30.0)

        d_add = d1 + d2
        self.assertEqual(d_add.to_meters, 80.0)

        d_sub = d1 - d2
        self.assertEqual(d_sub.to_meters, 20.0)

    def test_time_arithmetic(self):
        t1 = Time.from_seconds(30.0)
        t2 = Time.from_seconds(15.0)

        t_add = t1 + t2
        self.assertEqual(t_add.to_seconds, 45.0)

        t_sub = t1 - t2
        self.assertEqual(t_sub.to_seconds, 15.0)

    def test_mass_arithmetic(self):
        m1 = Mass.from_kg(10.0)
        m2 = Mass.from_kg(4.0)
        self.assertEqual((m1 + m2).to_kg, 14.0)
        self.assertEqual((m1 - m2).to_kg, 6.0)

    def test_velocity_change(self):
        v = Speed.from_ms(10.0)
        v_delta = Acceleration(2.0) * Time.from_seconds(5.0)
        v2 = v + v_delta
        self.assertEqual(v2.to_ms, 20.0)

    def test_scalar_mul(self):
        v = Speed.from_ms(10.0) * 0.5
        self.assertEqual(v.to_ms, 5.0)
        zero = Speed.from_ms(10.0) * 0.0
        self.assertEqual(zero.to_ms, 0.0)

    def test_scalar_div(self):
        v = Speed.from_ms(10.0) / 2.0
        self.assertEqual(v.to_ms, 5.0)

        d = Distance.from_meters(20.0) / 2.0
        self.assertEqual(d.to_meters, 10.0)

        a = Acceleration(10.0) / 2.0
        self.assertEqual(a.to_ms2, 5.0)

        t = Time.from_seconds(10.0) / 2.0
        self.assertEqual(t.to_seconds, 5.0)

        m = Mass.from_kg(10.0) / 2.0
        self.assertEqual(m.to_kg, 5.0)

    def test_acceleration_scalar_mul(self):
        a = Acceleration(9.8) * 0.5
        self.assertEqual(a.to_ms2, 4.9)

        zero = Acceleration(9.8) * 0.0
        self.assertEqual(zero.to_ms2, 0.0)

    def test_distance_div(self):
        d1 = Distance.from_meters(100.0)
        d2 = Distance.from_meters(20.0)

        ratio = d1 / d2
        self.assertEqual(ratio, 5.0)

        t = Distance.from_meters(100.0) / Speed.from_ms(10.0)
        self.assertEqual(t.to_seconds, 10.0)

        v = Distance.from_meters(100.0) / Time.from_seconds(10.0)
        self.assertEqual(v.to_ms, 10.0)

    def test_mass_div(self):
        m1 = Mass.from_kg(10.0)
        m2 = Mass.from_kg(2.0)
        self.assertEqual(m1 / m2, 5.0)

    def test_speed_div(self):
        s1 = Speed.from_ms(20.0)
        s2 = Speed.from_kmh(36.0)

        ratio = s1 / s2
        self.assertAlmostEqual(ratio, 2.0, places=6)

    def test_time_div(self):
        t1 = Time.from_seconds(20.0)
        t2 = Time.from_minutes(1.0 / 3.0)

        ratio = t1 / t2
        self.assertAlmostEqual(ratio, 1.0, places=6)

    def test_pressure_div(self):
        p1 = Pressure.from_kpa(200.0)
        p2 = Pressure.from_bar(1.0)

        ratio = p1 / p2
        self.assertAlmostEqual(ratio, 2.0, places=6)

    def test_power_div(self):
        p1 = Power.from_kw(100.0)
        p2 = Power.from_hp(100.0)

        ratio = p1 / p2
        self.assertAlmostEqual(ratio, 100.0 / p2.to_kw, places=6)

    def test_torque_div(self):
        t1 = Torque.from_nm(20.0)
        t2 = Torque.from_kgfm(1.0)

        ratio = t1 / t2
        self.assertAlmostEqual(ratio, 20.0 / 9.80665, places=6)

    def test_angle_div(self):
        a1 = Angle.from_degrees(180.0)
        a2 = Angle.from_degrees(90.0)

        ratio = a1 / a2
        self.assertAlmostEqual(ratio, 2.0, places=6)

    def test_advanced_divisions(self):
        # Speed / Acceleration = Time
        t = Speed.from_ms(10.0) / Acceleration(2.0)
        self.assertEqual(t.to_seconds, 5.0)

        # Speed / Time = Acceleration
        acc = Speed.from_ms(10.0) / Time.from_seconds(2.0)
        self.assertEqual(acc.to_ms2, 5.0)


    def test_rmul_operations(self):
        v = 2.0 * Speed.from_ms(10.0)
        self.assertEqual(v.to_ms, 20.0)

        a = 0.5 * Acceleration(10.0)
        self.assertEqual(a.to_ms2, 5.0)

        t = 3.0 * Time.from_seconds(10.0)
        self.assertEqual(t.to_seconds, 30.0)

        d = 4.0 * Distance.from_meters(10.0)
        self.assertEqual(d.to_meters, 40.0)

        m = 2.0 * Mass.from_kg(5.0)
        self.assertEqual(m.to_kg, 10.0)

        d2 = Time.from_seconds(5.0) * Speed.from_ms(10.0)
        self.assertEqual(d2.to_meters, 50.0)

        a2 = Time.from_seconds(2.0) * Acceleration(5.0)
        self.assertEqual(a2.to_ms, 10.0)

    def test_guards(self):
        with self.assertRaises(ValueError):
            Distance.from_meters(10.0) / Distance.from_meters(0.0)
        with self.assertRaises(ValueError):
            Distance.from_meters(10.0) / Speed.from_ms(0.0)
        with self.assertRaises(ValueError):
            Distance.from_meters(10.0) / Time.from_seconds(0.0)
        with self.assertRaises(ValueError):
            Mass.from_kg(10.0) / Mass.from_kg(0.0)
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) / Speed.from_ms(0.0)
        with self.assertRaises(ValueError):
            Time.from_seconds(10.0) / Time.from_seconds(0.0)
        with self.assertRaises(ValueError):
            Pressure.from_kpa(10.0) / Pressure.from_kpa(0.0)
        with self.assertRaises(ValueError):
            Power.from_kw(10.0) / Power.from_kw(0.0)
        with self.assertRaises(ValueError):
            Torque.from_nm(10.0) / Torque.from_nm(0.0)
        with self.assertRaises(ValueError):
            Angle.from_degrees(10.0) / Angle.from_degrees(0.0)
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) / Acceleration(0.0)
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) / Time.from_seconds(0.0)
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) / 0.0
        with self.assertRaises(ValueError):
            Distance.from_meters(10.0) / 0.0
        with self.assertRaises(ValueError):
            Acceleration(1.0) / 0.0
        with self.assertRaises(ValueError):
            Time.from_seconds(1.0) / 0.0
        with self.assertRaises(ValueError):
            Mass.from_kg(1.0) / 0.0
        with self.assertRaises(TypeError):
            Speed.from_ms(10.0) + 1.0
        with self.assertRaises(TypeError):
            1.0 + Speed.from_ms(10.0)
        with self.assertRaises(TypeError):
            Speed.from_ms(10.0) - 1.0

        # Speed / Speed is a supported same-dimension ratio.
        self.assertEqual(
            Speed.from_ms(10.0) / Speed.from_ms(10.0),
            1.0
        )



class TestSignPolicy(unittest.TestCase):
    """Sign policy (see README "Sign policy"): identical in all languages."""

    def test_non_negative_quantities_reject_negative(self):
        for make in (Speed.from_ms, Mass.from_kg, Distance.from_meters,
                     Pressure.from_kpa, Volume.from_liters, Time.from_seconds):
            with self.assertRaises(ValueError):
                make(-1.0)
        # Zero and -0.0 are allowed.
        self.assertEqual(Speed.from_ms(0.0).to_ms, 0.0)
        self.assertEqual(Speed.from_ms(-0.0).to_ms, 0.0)

    def test_speed_rejects_negative_in_all_units(self):
        with self.assertRaises(ValueError):
            Speed.from_kmh(-36.0)
        with self.assertRaises(ValueError):
            Speed.from_mph(-1.0)

    def test_strictly_positive_quantities(self):
        for make in (Efficiency.from_kml, EvEfficiency.from_km_per_kwh):
            with self.assertRaises(ValueError):
                make(0.0)
            with self.assertRaises(ValueError):
                make(-1.0)

    def test_temperature_lower_bound(self):
        self.assertAlmostEqual(
            Temperature.from_celsius(-273.15).to_celsius, -273.15, places=9)
        with self.assertRaises(ValueError):
            Temperature.from_celsius(-273.16)

    def test_signed_quantities_allow_negative(self):
        self.assertAlmostEqual(Acceleration.from_ms2(-9.8).to_ms2, -9.8, places=9)
        self.assertAlmostEqual(Angle.from_degrees(-90.0).to_degrees, -90.0, places=9)
        self.assertAlmostEqual(Power.from_kw(-1.0).to_kw, -1.0, places=9)
        self.assertAlmostEqual(Torque.from_nm(-1.0).to_nm, -1.0, places=9)

    def test_arithmetic_results_follow_same_policy(self):
        with self.assertRaises(ValueError):
            Speed.from_ms(10.0) - Speed.from_ms(20.0)
        self.assertAlmostEqual(
            (Acceleration.from_ms2(5.0) - Acceleration.from_ms2(10.0)).to_ms2,
            -5.0, places=9)

if __name__ == '__main__':
    unittest.main()
