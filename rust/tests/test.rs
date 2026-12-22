/*
  Copyright (C) 2026 hidenorly

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
*/

#[cfg(test)]
mod tests {
    const EPSILON: f64 = 0.001;

    use unit_conversion::Speed;

    #[test]
    fn test_speed_conversion() {
        // test km/h -> mph
        let s1 = Speed::from_kmh(60.0);
        assert!((s1.to_kmh() - 60.0).abs() < EPSILON);
        assert!((s1.to_mph() - 37.2823).abs() < EPSILON);
        assert!((s1.to_ms() - 60.0/3.6).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", s1), format!("{} m/s", s1.to_ms()));

        // test mph -> km/h
        let s2 = Speed::from_mph(60.0);
        assert!((s2.to_mph() - 60.0).abs() < EPSILON);
        assert!((s2.to_kmh() - 96.5606).abs() < EPSILON);
        assert!((s2.to_ms() - 60.0*0.44704).abs() < EPSILON);

        // test zero
        let s3 = Speed::from_kmh(0.0);
        assert_eq!(s3.to_kmh(), 0.0);
        assert_eq!(s3.to_mph(), 0.0);
        assert_eq!(s3.to_ms(), 0.0);

        // test identicality
        let original = 120.5;
        let s4 = Speed::from_kmh(original);
        assert!( (s4.to_kmh() - original).abs() < 0.000001);

        // test m/s -> km/h
        let s5 = Speed::from_ms(60.0/3.6);
        assert!((s5.to_ms() - 60.0/3.6).abs() < EPSILON);
        assert!((s5.to_kmh() - 60.0).abs() < EPSILON);
        assert!((s5.to_mph() - 37.2823).abs() < EPSILON);

        // comparison
        let s_a = Speed::from_ms(10.0);
        let s_b = Speed::from_ms(20.0);
        assert!(s_a < s_b);
        assert!(s_b > s_a);
        assert!(s_a <= s_b);
        assert!(s_b >= s_a);
        assert!(s_a != s_b);

        assert_eq!(s_a, Speed::from_ms(10.0));
        assert!(s_a.partial_cmp(&s_b) == Some(std::cmp::Ordering::Less));

        // extreme value
        let huge = 1e12;
        let s_huge = Speed::from_kmh(huge);
        assert!((s_huge.to_kmh() - huge).abs() < 1e-3);
    }

    #[test]
    #[should_panic]
    fn test_speed_negative_guard() {
        Speed::from_kmh(-1.0);
    }

    #[test]
    #[should_panic]
    fn test_speed_nan_guard() {
        Speed::from_ms(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_speed_inf_guard() {
        Speed::from_ms(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_speed_neg_inf_guard() {
        Speed::from_ms(f64::NEG_INFINITY);
    }

    #[test]
    fn test_speed_compound_assignment() {
        let mut s = Speed::from_ms(10.0);
        s += Speed::from_ms(5.0);
        assert!((s.to_ms() - 15.0).abs() < 1e-9);
        s -= Speed::from_ms(3.0);
        assert!((s.to_ms() - 12.0).abs() < 1e-9);
    }

    #[test]
    fn test_speed_scalar_compound_assignment() {
        let mut s = Speed::from_ms(10.0);
        s *= 2.0;
        assert!((s.to_ms() - 20.0).abs() < 1e-9);
        s /= 4.0;
        assert!((s.to_ms() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_speed_compound_div_scalar_zero() {
        let mut s = Speed::from_ms(10.0);
        s /= 0.0;
    }

    #[test]
    #[should_panic]
    fn test_speed_compound_sub_negative() {
        let mut s = Speed::from_ms(10.0);
        s -= Speed::from_ms(20.0);
    }

    use unit_conversion::Temperature;

    #[test]
    fn test_temp_conversion() {
        // 32 F -> 0 C
        let t1 = Temperature::from_fahrenheit(32.0);
        assert!((t1.to_fahrenheit() - 32.0).abs() < EPSILON);
        assert!((t1.to_celsius() - 0.0).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", t1), format!("{} °C", t1.to_celsius()));

        // 100 C -> 212 F
        let t2 = Temperature::from_celsius(100.0);
        assert!((t2.to_celsius() - 100.0).abs() < EPSILON);
        assert!((t2.to_fahrenheit() - 212.0).abs() < EPSILON);

        // 0 C -> 273.15 K
        let t3 = Temperature::from_celsius(0.0);
        assert!((t3.to_celsius() - 0.0).abs() < EPSILON);
        assert_eq!(t3.to_kelvin(), 273.15);

        // 0 C -> 273.15 K
        let t4 = Temperature::from_kelvin(273.15);
        assert_eq!(t4.to_kelvin(), 273.15);
        assert!((t4.to_celsius() - 0.0).abs() < EPSILON);

        // Comparison
        let ta = Temperature::from_celsius(10.0);
        let tb = Temperature::from_celsius(20.0);
        assert!(ta < tb);
        assert!(tb > ta);
        assert!(ta <= tb);
        assert!(tb >= ta);
        assert!(ta != tb);
        assert_eq!(ta, Temperature::from_celsius(10.0));
        assert!(ta.partial_cmp(&tb) == Some(std::cmp::Ordering::Less));

        // Kelvin boundary
        let tk = Temperature::from_kelvin(0.0);
        assert!((tk.to_celsius() + 273.15).abs() < 1e-9);
        assert!((tk.to_fahrenheit() + 459.67).abs() < EPSILON);

        // +/- operator
        let temperature = Temperature::from_celsius(20.0);
        let delta = Temperature::from_celsius(0.5);

        assert!((temperature + delta).to_celsius() - 20.5 < 1e-9);
        assert!((temperature - delta).to_celsius() - 19.5 < 1e-9);

        let absolute_zero = Temperature::from_celsius(-273.15);
        let delta = Temperature::from_celsius(0.2);

        assert!(std::panic::catch_unwind(|| absolute_zero - delta).is_err());

    }

    #[test]
    fn test_absolute_zero() {
        let t = Temperature::from_kelvin(0.0);
        assert!((t.to_celsius() - (-273.15)).abs() < 1e-9);
        assert!((t.to_fahrenheit() - (-459.67)).abs() < EPSILON);
    }

    #[test]
    #[should_panic]
    fn test_below_absolute_zero_celsius() {
        Temperature::from_celsius(-274.0);
    }

    #[test]
    #[should_panic]
    fn test_below_absolute_zero_fahrenheit() {
        Temperature::from_fahrenheit(-500.0);
    }

    #[test]
    #[should_panic]
    fn test_below_absolute_zero_kelvin() {
        Temperature::from_kelvin(-1.0);
    }

    #[test]
    #[should_panic]
    fn test_temperature_nan_guard() {
        Temperature::from_kelvin(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_temperature_inf_guard() {
        Temperature::from_celsius(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_temperature_neg_inf_guard() {
        Temperature::from_celsius(f64::NEG_INFINITY);
    }


    use unit_conversion::Mass;

    #[test]
    fn test_mass_conversion() {
        // 1000g -> 1kg
        let w = Mass::from_gram(1000.0);
        assert_eq!(w.to_gram(), 1000.0);
        assert_eq!(w.to_kg(), 1.0);
        // Display test
        assert_eq!(format!("{}", w), format!("{} kg", w.to_kg()));

        // 1lb -> 0.45359kg
        let w2 = Mass::from_lb(1.0);
        assert!((w2.to_lb() - 1.0).abs() < EPSILON);
        assert!((w2.to_kg() - 0.453592).abs() < EPSILON);

        // 1kg -> 2.20462lb
        let w3 = Mass::from_kg(1.0);
        assert_eq!(w3.to_kg(), 1.0);
        assert!((w3.to_lb() - 2.20462).abs() < EPSILON);

        // 1lb -> 16oz
        let w4 = Mass::from_lb(1.0);
        assert!((w4.to_lb() - 1.0).abs() < EPSILON);
        assert!((w4.to_oz() - 16.0).abs() < EPSILON);

        // 1oz conversion branch
        let w5 = Mass::from_oz(16.0);
        assert!((w5.to_lb() - 1.0).abs() < EPSILON);

        // Comparison
        let m1 = Mass::from_kg(1.0);
        let m2 = Mass::from_kg(2.0);
        assert!(m1 < m2);
        assert!(m2 > m1);
        assert!(m1 <= m2);
        assert!(m2 >= m1);
        assert!(m1 != m2);
        assert_eq!(m1, Mass::from_kg(1.0));
        assert!(m1.partial_cmp(&m2) == Some(std::cmp::Ordering::Less));

        // zero is valid for every constructor
        assert!(std::panic::catch_unwind(|| Mass::from_kg(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Mass::from_gram(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Mass::from_lb(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Mass::from_oz(0.0)).is_ok());

        // extreme value
        let massive = 1e15;
        assert_eq!(Mass::from_kg(massive).to_kg(), massive);
    }

    #[test]
    #[should_panic]
    fn test_mass_negative_guard() {
        Mass::from_kg(-1.0);
    }

    #[test]
    #[should_panic]
    fn test_mass_nan_guard() {
        Mass::from_gram(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_mass_inf_guard() {
        Mass::from_kg(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_mass_neg_inf_guard() {
        Mass::from_kg(f64::NEG_INFINITY);
    }

    #[test]
    fn test_mass_compound_assignment() {
        let mut m = Mass::from_kg(10.0);
        m += Mass::from_kg(5.0);
        assert!((m.to_kg() - 15.0).abs() < 1e-9);
        m -= Mass::from_kg(3.0);
        assert!((m.to_kg() - 12.0).abs() < 1e-9);
    }

    #[test]
    fn test_mass_scalar_compound_assignment() {
        let mut m = Mass::from_kg(10.0);
        m *= 2.0;
        assert!((m.to_kg() - 20.0).abs() < 1e-9);
        m /= 4.0;
        assert!((m.to_kg() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_mass_compound_div_scalar_zero() {
        let mut m = Mass::from_kg(10.0);
        m /= 0.0;
    }

    #[test]
    #[should_panic]
    fn test_mass_compound_mul_negative() {
        let mut m = Mass::from_kg(10.0);
        m *= -1.0;
    }

    use unit_conversion::Distance;

    #[test]
    fn test_distance_conversion() {
        // 1.0 km -> 1000.0 m
        let d_km = Distance::from_km(1.0);
        assert_eq!(d_km.to_km(), 1.0);
        assert_eq!(d_km.to_meters(), 1000.0);
        // Display test
        assert_eq!(format!("{}", d_km), format!("{} m", d_km.to_meters()));

        // 1.0 mile -> 1.609344 km
        let d_mile = Distance::from_mile(1.0);
        assert!((d_mile.to_mile() - 1.0).abs() < EPSILON);
        assert!((d_mile.to_km() - 1.609344).abs() < EPSILON);

        // 1.0 ft -> 12.0 inch
        let d_ft = Distance::from_feet(1.0);
        assert!((d_ft.to_feet() - 1.0).abs() < EPSILON);
        assert!((d_ft.to_inch() - 12.0).abs() < EPSILON);

        // 100.0 inch -> 2.54 m
        let d_in = Distance::from_inch(100.0);
        assert!((d_in.to_inch() - 100.0).abs() < EPSILON);
        assert!((d_in.to_meters() - 2.54).abs() < EPSILON);

        // 1000.0 mm -> 1.0m
        let d_mm = Distance::from_mm(1000.0);
        assert_eq!(d_mm.to_meters(), 1.0);

        // Comparison
        let da = Distance::from_meters(10.0);
        let db = Distance::from_meters(20.0);
        assert!(da < db);
        assert!(db > da);
        assert!(da <= db);
        assert!(db >= da);
        assert!(da != db);
        assert_eq!(da, Distance::from_meters(10.0));
        assert!(da.partial_cmp(&db) == Some(std::cmp::Ordering::Less));

        // zero is valid for every constructor
        assert!(std::panic::catch_unwind(|| Distance::from_meters(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Distance::from_km(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Distance::from_mile(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Distance::from_feet(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Distance::from_inch(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Distance::from_mm(0.0)).is_ok());
    }

    #[test]
    #[should_panic]
    fn test_distance_mm_guard() {
        Distance::from_mm(-1.0);
    }

    #[test]
    #[should_panic]
    fn test_distance_meters_guard() {
        Distance::from_meters(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_distance_km_guard() {
        Distance::from_km(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_distance_mile_guard() {
        Distance::from_mile(f64::NEG_INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_distance_feet_guard() {
        Distance::from_feet(-1.0);
    }

    #[test]
    #[should_panic]
    fn test_distance_inch_guard() {
        Distance::from_inch(f64::NAN);
    }

    #[test]
    fn test_distance_compound_assignment() {
        let mut d = Distance::from_meters(100.0);
        d += Distance::from_meters(50.0);
        assert!((d.to_meters() - 150.0).abs() < 1e-9);
        d -= Distance::from_meters(25.0);
        assert!((d.to_meters() - 125.0).abs() < 1e-9);
    }

    #[test]
    fn test_distance_scalar_compound_assignment() {
        let mut d = Distance::from_meters(10.0);
        d *= 3.0;
        assert!((d.to_meters() - 30.0).abs() < 1e-9);
        d /= 2.0;
        assert!((d.to_meters() - 15.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_distance_compound_div_scalar_zero() {
        let mut d = Distance::from_meters(10.0);
        d /= 0.0;
    }

    #[test]
    #[should_panic]
    fn test_distance_compound_sub_negative() {
        let mut d = Distance::from_meters(10.0);
        d -= Distance::from_meters(20.0);
    }

    use unit_conversion::Pressure;

    #[test]
    fn test_pressure_conversion() {
        let p = Pressure::from_bar(2.5);
        assert!((p.to_bar() - 2.5).abs() < EPSILON);
        assert!((p.to_kpa() - 250.0).abs() < EPSILON);
        assert!((p.to_psi() - 36.2594).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", p), format!("{} kPa", p.to_kpa()));

        let p2 = Pressure::from_kpa(250.0);
        assert!((p2.to_bar() - 2.5).abs() < EPSILON);
        assert!((p2.to_kpa() - 250.0).abs() < EPSILON);
        assert!((p2.to_psi() - 36.2594).abs() < EPSILON);

        let p3 = Pressure::from_psi(36.2594);
        assert!((p3.to_bar() - 2.5).abs() < EPSILON);
        assert!((p3.to_kpa() - 250.0).abs() < EPSILON);
        assert!((p3.to_psi() - 36.2594).abs() < EPSILON);

        // Comparison
        let pa = Pressure::from_bar(1.0);
        let pb = Pressure::from_bar(2.0);
        assert!(pa < pb);
        assert!(pb > pa);
        assert!(pa <= pb);
        assert!(pb >= pa);
        assert!(pa != pb);
        assert_eq!(pa, Pressure::from_bar(1.0));
        assert!(pa.partial_cmp(&pb) == Some(std::cmp::Ordering::Less));

        // zero is valid for every constructor
        assert!(std::panic::catch_unwind(|| Pressure::from_bar(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Pressure::from_kpa(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Pressure::from_psi(0.0)).is_ok());
    }

    #[test]
    #[should_panic]
    fn test_pressure_negative_guard() {
        Pressure::from_bar(-0.1);
    }

    #[test]
    #[should_panic]
    fn test_pressure_nan_guard() {
        Pressure::from_psi(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_pressure_inf_guard() {
        Pressure::from_kpa(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_pressure_neg_inf_guard() {
        Pressure::from_bar(f64::NEG_INFINITY);
    }

    #[test]
    fn test_pressure_add_sub() {
        let p1 = Pressure::from_kpa(200.0);
        let p2 = Pressure::from_kpa(50.0);
        assert!(((p1 + p2).to_kpa() - 250.0).abs() < 1e-9);
        assert!(((p1 - p2).to_kpa() - 150.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_pressure_sub_negative() {
        let _ = Pressure::from_kpa(50.0) - Pressure::from_kpa(100.0);
    }

    #[test]
    fn test_pressure_compound_assignment() {
        let mut p = Pressure::from_kpa(100.0);
        p += Pressure::from_kpa(50.0);
        assert!((p.to_kpa() - 150.0).abs() < 1e-9);
        p -= Pressure::from_kpa(25.0);
        assert!((p.to_kpa() - 125.0).abs() < 1e-9);
    }

    #[test]
    fn test_pressure_scalar_operations() {
        let p = Pressure::from_kpa(100.0);
        assert!(((p * 2.0).to_kpa() - 200.0).abs() < 1e-9);
        assert!(((2.0 * p).to_kpa() - 200.0).abs() < 1e-9);
        assert!(((p / 4.0).to_kpa() - 25.0).abs() < 1e-9);
    }

    #[test]
    fn test_pressure_scalar_compound_assignment() {
        let mut p = Pressure::from_kpa(100.0);
        p *= 2.0;
        assert!((p.to_kpa() - 200.0).abs() < 1e-9);
        p /= 4.0;
        assert!((p.to_kpa() - 50.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_pressure_div_scalar_zero() {
        let _ = Pressure::from_kpa(100.0) / 0.0;
    }

    #[test]
    #[should_panic]
    fn test_pressure_scalar_negative() {
        let _ = Pressure::from_kpa(100.0) * -1.0;
    }

    #[test]
    #[should_panic]
    fn test_pressure_compound_scalar_negative() {
        let mut p = Pressure::from_kpa(100.0);
        p *= -1.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_pressure_compound_div_scalar_zero() {
        let mut p = Pressure::from_kpa(100.0);
        p /= 0.0;
    }

    use unit_conversion::Power;

    #[test]
    fn test_power_conversion() {
        let p = Power::from_kw(100.0);
        assert!((p.to_ps() - 135.962).abs() < 0.001);
        assert!((p.to_hp() - 134.102).abs() < 0.001);
        // Display test
        assert_eq!(format!("{}", p), format!("{} kW", p.to_kw()));

        // Test from_ps and from_hp constructors
        let p_ps = Power::from_ps(135.962);
        assert!((p_ps.to_kw() - 100.0).abs() < 0.1);

        let p_hp = Power::from_hp(134.102);
        assert!((p_hp.to_kw() - 100.0).abs() < 0.1);

        // Comparison
        let pa = Power::from_kw(50.0);
        let pb = Power::from_kw(100.0);
        assert!(pa < pb);
        assert!(pb > pa);
        assert!(pa <= pb);
        assert!(pb >= pa);
        assert!(pa != pb);
        assert_eq!(pa, Power::from_kw(50.0));
        assert!(pa.partial_cmp(&pb) == Some(std::cmp::Ordering::Less));

        // zero is valid for every constructor
        assert!(std::panic::catch_unwind(|| Power::from_kw(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Power::from_ps(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Power::from_hp(0.0)).is_ok());
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_nan_guard_kw() {
        Power::from_kw(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_nan_guard_ps() {
        Power::from_ps(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_nan_guard_hp() {
        Power::from_hp(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_infinity_guard_kw() {
        Power::from_kw(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_infinity_guard_ps() {
        Power::from_ps(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_infinity_guard_hp() {
        Power::from_hp(f64::INFINITY);
    }

    #[test]
    fn test_power_negative_value() {
        assert!((Power::from_kw(-0.1).to_kw() - (-0.1)).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_neg_guard_kw() {
        Power::from_kw(f64::NEG_INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_neg_guard_ps() {
        Power::from_ps(f64::NEG_INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_power_conversion_neg_guard_hp() {
        Power::from_hp(f64::NEG_INFINITY);
    }

    #[test]
    fn test_power_add_sub() {
        let p1 = Power::from_kw(100.0);
        let p2 = Power::from_kw(25.0);
        assert!(((p1 + p2).to_kw() - 125.0).abs() < 1e-9);
        assert!(((p1 - p2).to_kw() - 75.0).abs() < 1e-9);
    }

    #[test]
    fn test_power_sub_negative() {
        let p = Power::from_kw(25.0) - Power::from_kw(50.0);
        assert!((p.to_kw() - (-25.0)).abs() < 1e-9);
    }

    #[test]
    fn test_power_compound_assignment() {
        let mut p = Power::from_kw(100.0);
        p += Power::from_kw(50.0);
        assert!((p.to_kw() - 150.0).abs() < 1e-9);
        p -= Power::from_kw(25.0);
        assert!((p.to_kw() - 125.0).abs() < 1e-9);
    }

    #[test]
    fn test_power_scalar_operations() {
        let p = Power::from_kw(100.0);
        assert!(((p * 2.0).to_kw() - 200.0).abs() < 1e-9);
        assert!(((2.0 * p).to_kw() - 200.0).abs() < 1e-9);
        assert!(((p / 4.0).to_kw() - 25.0).abs() < 1e-9);
    }

    #[test]
    fn test_power_scalar_compound_assignment() {
        let mut p = Power::from_kw(100.0);
        p *= 2.0;
        assert!((p.to_kw() - 200.0).abs() < 1e-9);
        p /= 4.0;
        assert!((p.to_kw() - 50.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_power_div_scalar_zero() {
        let _ = Power::from_kw(100.0) / 0.0;
    }

    #[test]
    fn test_power_scalar_negative() {
        let p = Power::from_kw(100.0) * -1.0;
        assert!((p.to_kw() - (-100.0)).abs() < 1e-9);
    }

    #[test]
    fn test_power_compound_scalar_negative() {
        let mut p = Power::from_kw(100.0);
        p *= -1.0;
        assert!((p.to_kw() - (-100.0)).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_power_compound_div_scalar_zero() {
        let mut p = Power::from_kw(100.0);
        p /= 0.0;
    }

    use unit_conversion::Torque;

    #[test]
    fn test_torque_conversion() {
        let t = Torque::from_lbft(1.0);
        assert!((t.to_lbft() - 1.0).abs() < EPSILON);
        assert!((t.to_nm() - 1.355818).abs() < EPSILON);
        assert!((t.to_kgfm() - 0.138255).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", t), format!("{} Nm", t.to_nm()));

        let t2 = Torque::from_nm(1.355818);
        assert!((t2.to_lbft() - 1.0).abs() < EPSILON);
        assert!((t2.to_nm() - 1.355818).abs() < EPSILON);
        assert!((t2.to_kgfm() - 0.138255).abs() < EPSILON);

        let t3 = Torque::from_kgfm(0.138255);
        assert!((t3.to_lbft() - 1.0).abs() < EPSILON);
        assert!((t3.to_nm() - 1.355818).abs() < EPSILON);
        assert!((t3.to_kgfm() - 0.138255).abs() < EPSILON);

        // Comparison
        let ta = Torque::from_nm(10.0);
        let tb = Torque::from_nm(20.0);
        assert!(ta < tb);
        assert!(tb > ta);
        assert!(ta <= tb);
        assert!(tb >= ta);
        assert!(ta != tb);
        assert_eq!(ta, Torque::from_nm(10.0));
        assert!(ta.partial_cmp(&tb) == Some(std::cmp::Ordering::Less));

        // zero is valid for every constructor
        assert!(std::panic::catch_unwind(|| Torque::from_nm(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Torque::from_kgfm(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Torque::from_lbft(0.0)).is_ok());
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_nan_guard_kw() {
        Torque::from_nm(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_nan_guard_kgfm() {
        Torque::from_kgfm(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_nan_guard_lbft() {
        Torque::from_lbft(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_inf_guard_kw() {
        Torque::from_nm(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_inf_guard_kgfm() {
        Torque::from_kgfm(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_inf_guard_lbft() {
        Torque::from_lbft(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_neg_guard_kw() {
        Torque::from_nm(f64::NEG_INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_neg_guard_kgfm() {
        Torque::from_kgfm(f64::NEG_INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_torque_conversion_neg_guard_lbft() {
        Torque::from_lbft(f64::NEG_INFINITY);
    }

    #[test]
    fn test_torque_negative_value() {
        assert!((Torque::from_nm(-1.0).to_nm() - (-1.0)).abs() < 1e-9);
    }

    #[test]
    fn test_torque_add_sub() {
        let t1 = Torque::from_nm(100.0);
        let t2 = Torque::from_nm(25.0);
        assert!(((t1 + t2).to_nm() - 125.0).abs() < 1e-9);
        assert!(((t1 - t2).to_nm() - 75.0).abs() < 1e-9);
    }

    #[test]
    fn test_torque_sub_negative() {
        let t = Torque::from_nm(25.0) - Torque::from_nm(50.0);
        assert!((t.to_nm() - (-25.0)).abs() < 1e-9);
    }

    #[test]
    fn test_torque_compound_assignment() {
        let mut t = Torque::from_nm(100.0);
        t += Torque::from_nm(50.0);
        assert!((t.to_nm() - 150.0).abs() < 1e-9);
        t -= Torque::from_nm(25.0);
        assert!((t.to_nm() - 125.0).abs() < 1e-9);
    }

    #[test]
    fn test_torque_scalar_operations() {
        let t = Torque::from_nm(100.0);
        assert!(((t * 2.0).to_nm() - 200.0).abs() < 1e-9);
        assert!(((2.0 * t).to_nm() - 200.0).abs() < 1e-9);
        assert!(((t / 4.0).to_nm() - 25.0).abs() < 1e-9);
    }

    #[test]
    fn test_torque_scalar_compound_assignment() {
        let mut t = Torque::from_nm(100.0);
        t *= 2.0;
        assert!((t.to_nm() - 200.0).abs() < 1e-9);
        t /= 4.0;
        assert!((t.to_nm() - 50.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_torque_div_scalar_zero() {
        let _ = Torque::from_nm(100.0) / 0.0;
    }

    #[test]
    fn test_torque_scalar_negative() {
        let t = Torque::from_nm(100.0) * -1.0;
        assert!((t.to_nm() - (-100.0)).abs() < 1e-9);
    }

    #[test]
    fn test_torque_compound_scalar_negative() {
        let mut t = Torque::from_nm(100.0);
        t *= -1.0;
        assert!((t.to_nm() - (-100.0)).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_torque_compound_div_scalar_zero() {
        let mut t = Torque::from_nm(100.0);
        t /= 0.0;
    }

    use unit_conversion::Angle;

    use std::f64::consts::PI;

    #[test]
    fn test_angle_conversion() {
        let a = Angle::from_degrees(180.0);
        assert!((a.to_degrees() - 180.0).abs() < EPSILON);
        assert!((a.to_radians() - PI).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", a), format!("{} rad", a.to_radians()));

        let a2 = Angle::from_radians(PI / 2.0);
        assert!((a2.to_radians() - (PI/2.0)).abs() < EPSILON);
        assert!((a2.to_degrees() - 90.0).abs() < EPSILON);

        // Test normalized methods (added)
        let a3 = Angle::from_degrees(370.0);
        assert!((a3.normalized().to_degrees() - 10.0).abs() < EPSILON);

        // Test negative normalization branch: r < 0.0 in normalized()
        let a_neg_norm = Angle::from_degrees(-10.0);
        assert!((a_neg_norm.normalized().to_degrees() - 350.0).abs() < EPSILON);

        let a4 = Angle::from_degrees(-190.0);
        assert!((a4.normalized_signed().to_degrees() - 170.0).abs() < EPSILON);

        // Test negative branch for normalized_signed(): r < 0.0
        let a_neg_signed = Angle::from_degrees(-370.0);
        assert!((a_neg_signed.normalized_signed().to_degrees() - (-10.0)).abs() < EPSILON);

        // Comparison
        let aa = Angle::from_degrees(10.0);
        let ab = Angle::from_degrees(20.0);
        assert!(aa < ab);
        assert!(ab > aa);
        assert!(aa <= ab);
        assert!(ab >= aa);
        assert!(aa != ab);
        assert_eq!(aa, Angle::from_degrees(10.0));
        assert!(aa.partial_cmp(&ab) == Some(std::cmp::Ordering::Less));
    }

    #[test]
    #[should_panic]
    fn test_angle_nan_guard() {
        Angle::from_degrees(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_angle_inf_guard() {
        Angle::from_degrees(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_angle_neg_inf_guard() {
        Angle::from_degrees(f64::NEG_INFINITY);
    }

    #[test]
    fn test_angle_add_sub() {
        let a1 = Angle::from_degrees(120.0);
        let a2 = Angle::from_degrees(30.0);
        assert!(((a1 + a2).to_degrees() - 150.0).abs() < 1e-9);
        assert!(((a1 - a2).to_degrees() - 90.0).abs() < 1e-9);

        let negative = a2 - a1;
        assert!((negative.to_degrees() + 90.0).abs() < 1e-9);
    }

    #[test]
    fn test_angle_compound_assignment() {
        let mut a = Angle::from_degrees(120.0);
        a += Angle::from_degrees(30.0);
        assert!((a.to_degrees() - 150.0).abs() < 1e-9);
        a -= Angle::from_degrees(200.0);
        assert!((a.to_degrees() + 50.0).abs() < 1e-9);
    }

    #[test]
    fn test_angle_scalar_operations() {
        let a = Angle::from_degrees(30.0);
        assert!(((a * 2.0).to_degrees() - 60.0).abs() < 1e-9);
        assert!(((2.0 * a).to_degrees() - 60.0).abs() < 1e-9);
        assert!(((a / 2.0).to_degrees() - 15.0).abs() < 1e-9);
        assert!(((a * -2.0).to_degrees() + 60.0).abs() < 1e-9);
    }

    #[test]
    fn test_angle_scalar_compound_assignment() {
        let mut a = Angle::from_degrees(30.0);
        a *= 2.0;
        assert!((a.to_degrees() - 60.0).abs() < 1e-9);
        a /= -2.0;
        assert!((a.to_degrees() + 30.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_angle_div_scalar_zero() {
        let _ = Angle::from_degrees(30.0) / 0.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_angle_compound_div_scalar_zero() {
        let mut a = Angle::from_degrees(30.0);
        a /= 0.0;
    }

    use unit_conversion::Efficiency;

    #[test]
    fn test_efficiency_conversion() {
        let e_l100km = Efficiency::from_l100km(10.0);
        assert_eq!(e_l100km.to_l100km(), 10.0);
        assert_eq!(e_l100km.to_kml(), 10.0);
        assert!((e_l100km.to_mpg() - 23.5215).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", e_l100km), format!("{} km/L", e_l100km.to_kml()));

        let e_mpg = Efficiency::from_mpg(23.5215);
        assert!((e_mpg.to_mpg() - 23.5215).abs() < EPSILON);
        assert!((e_mpg.to_kml() - 10.0).abs() < EPSILON);
        assert!((e_mpg.to_l100km() - 10.0).abs() < EPSILON);

        let e_kml = Efficiency::from_kml(10.0);
        assert!((e_kml.to_kml() - 10.0).abs() < EPSILON);
        assert!((e_kml.to_mpg() - 23.5215).abs() < EPSILON);
        assert!((e_kml.to_l100km() - 10.0).abs() < EPSILON);

        // Comparison
        let ea = Efficiency::from_kml(10.0);
        let eb = Efficiency::from_kml(20.0);
        assert!(ea < eb);
        assert!(eb > ea);
        assert!(ea <= eb);
        assert!(eb >= ea);
        assert!(ea != eb);
        assert_eq!(ea, Efficiency::from_kml(10.0));
        assert!(ea.partial_cmp(&eb) == Some(std::cmp::Ordering::Less));
    }

    #[test]
    #[should_panic(expected = "Must be positive")]
    fn test_efficiency_panic() {
        let _ = Efficiency::from_kml(0.0);
        let _ = Efficiency::from_l100km(-1.0);
        let _ = Efficiency::from_mpg(0.0);

        let _ = Efficiency::from_kml(f64::NAN);
        let _ = Efficiency::from_l100km(f64::NAN);
        let _ = Efficiency::from_mpg(f64::NAN);
    }

    #[test]
    #[should_panic(expected = "Must be positive")]
    fn test_efficiency_inf_panic() {
        let _ = Efficiency::from_kml(f64::INFINITY);
    }

    #[test]
    #[should_panic(expected = "Must be positive")]
    fn test_efficiency_neg_inf_panic() {
        let _ = Efficiency::from_kml(f64::NEG_INFINITY);
    }

    #[test]
    fn test_efficiency_scalar_operations() {
        let e = Efficiency::from_kml(10.0);
        assert!(((e * 2.0).to_kml() - 20.0).abs() < 1e-9);
        assert!(((2.0 * e).to_kml() - 20.0).abs() < 1e-9);
        assert!(((e / 2.0).to_kml() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn test_efficiency_scalar_compound_assignment() {
        let mut e = Efficiency::from_kml(10.0);
        e *= 2.0;
        assert!((e.to_kml() - 20.0).abs() < 1e-9);
        e /= 4.0;
        assert!((e.to_kml() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_efficiency_div_scalar_zero() {
        let _ = Efficiency::from_kml(10.0) / 0.0;
    }

    #[test]
    #[should_panic]
    fn test_efficiency_scalar_negative() {
        let _ = Efficiency::from_kml(10.0) * -1.0;
    }

    #[test]
    #[should_panic]
    fn test_efficiency_compound_scalar_negative() {
        let mut e = Efficiency::from_kml(10.0);
        e *= -1.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_efficiency_compound_div_scalar_zero() {
        let mut e = Efficiency::from_kml(10.0);
        e /= 0.0;
    }

    use unit_conversion::EvEfficiency;

    #[test]
    fn test_ev_conversion() {
        let e = EvEfficiency::from_km_per_kwh(5.0);
        assert!((e.to_wh_per_km() - 200.0).abs() < EPSILON);
        assert!((e.to_kwh_per_100km() - 20.0).abs() < EPSILON);
        assert!((e.to_km_per_kwh() - 5.0).abs() < EPSILON);
        assert!((e.to_miles_per_kwh() - 3.11).abs() < 0.01);
        // Display test
        assert_eq!(format!("{}", e), format!("{} km/kWh", e.to_km_per_kwh()));

        // Comparison
        let eva = EvEfficiency::from_km_per_kwh(5.0);
        let evb = EvEfficiency::from_km_per_kwh(6.0);
        assert!(eva < evb);
        assert!(evb > eva);
        assert!(eva <= evb);
        assert!(evb >= eva);
        assert!(eva != evb);
        assert_eq!(eva, EvEfficiency::from_km_per_kwh(5.0));
        assert!(eva.partial_cmp(&evb) == Some(std::cmp::Ordering::Less));
    }

    #[test]
    fn test_matrix_from_wh_per_km() {
        let e = EvEfficiency::from_wh_per_km(200.0);
        assert!((e.to_km_per_kwh() - 5.0).abs() < EPSILON);
        assert!((e.to_wh_per_km() - 200.0).abs() < EPSILON);
        assert!((e.to_kwh_per_100km() - 20.0).abs() < EPSILON);
        assert!((e.to_miles_per_kwh() - 3.106).abs() < 0.01);
    }

    #[test]
    fn test_matrix_from_kwh_per_100km() {
        let e = EvEfficiency::from_kwh_per_100km(20.0);
        assert!((e.to_km_per_kwh() - 5.0).abs() < EPSILON);
        assert!((e.to_wh_per_km() - 200.0).abs() < EPSILON);
        assert!((e.to_kwh_per_100km() - 20.0).abs() < EPSILON);
        assert!((e.to_miles_per_kwh() - 3.106).abs() < 0.01);
    }

    #[test]
    fn test_matrix_from_miles_per_kwh() {
        let e = EvEfficiency::from_miles_per_kwh(1.0);
        assert!((e.to_km_per_kwh() - 1.609344).abs() < EPSILON);
        assert!((e.to_wh_per_km() - 621.371).abs() < EPSILON);
        assert!((e.to_kwh_per_100km() - 62.137).abs() < EPSILON);
        assert!((e.to_miles_per_kwh() - 1.0).abs() < EPSILON);
    }

    #[test]
    #[should_panic(expected = "Must be positive")]
    fn test_ev_panic() {
        let _ = EvEfficiency::from_km_per_kwh(0.0);
        let _ = EvEfficiency::from_wh_per_km(0.0);
        let _ = EvEfficiency::from_kwh_per_100km(0.0);
        let _ = EvEfficiency::from_miles_per_kwh(0.0);
        let _ = EvEfficiency::from_km_per_kwh(f64::NAN);
    }

    #[test]
    #[should_panic(expected = "Must be positive")]
    fn test_ev_inf_panic() {
        let _ = EvEfficiency::from_km_per_kwh(f64::INFINITY);
    }

    #[test]
    #[should_panic(expected = "Must be positive")]
    fn test_ev_neg_inf_panic() {
        let _ = EvEfficiency::from_km_per_kwh(f64::NEG_INFINITY);
    }

    #[test]
    fn test_ev_efficiency_scalar_operations() {
        let e = EvEfficiency::from_km_per_kwh(10.0);
        assert!(((e * 2.0).to_km_per_kwh() - 20.0).abs() < 1e-9);
        assert!(((2.0 * e).to_km_per_kwh() - 20.0).abs() < 1e-9);
        assert!(((e / 2.0).to_km_per_kwh() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn test_ev_efficiency_scalar_compound_assignment() {
        let mut e = EvEfficiency::from_km_per_kwh(10.0);
        e *= 2.0;
        assert!((e.to_km_per_kwh() - 20.0).abs() < 1e-9);
        e /= 4.0;
        assert!((e.to_km_per_kwh() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_ev_efficiency_div_scalar_zero() {
        let _ = EvEfficiency::from_km_per_kwh(10.0) / 0.0;
    }

    #[test]
    #[should_panic]
    fn test_ev_efficiency_scalar_negative() {
        let _ = EvEfficiency::from_km_per_kwh(10.0) * -1.0;
    }

    #[test]
    #[should_panic]
    fn test_ev_efficiency_compound_scalar_negative() {
        let mut e = EvEfficiency::from_km_per_kwh(10.0);
        e *= -1.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_ev_efficiency_compound_div_scalar_zero() {
        let mut e = EvEfficiency::from_km_per_kwh(10.0);
        e /= 0.0;
    }

    use unit_conversion::Volume;

    #[test]
    fn test_volume_conversion() {
        let v_l = Volume::from_liters(1.0);
        assert!((v_l.to_liters() - 1.0).abs() < EPSILON);
        assert!((v_l.to_ml() - 1000.0).abs() < EPSILON);
        assert!((v_l.to_us_gallons() - 0.264172).abs() < EPSILON);
        assert!((v_l.to_imp_gallons() - 0.219969).abs() < EPSILON);
        // Display test
        assert_eq!(format!("{}", v_l), format!("{} L", v_l.to_liters()));

        let v_ml = Volume::from_ml(100.0);
        assert!((v_ml.to_liters() - 0.1).abs() < EPSILON);
        assert!((v_ml.to_ml() - 100.0).abs() < EPSILON);
        assert!((v_ml.to_us_gallons() - 0.026417).abs() < EPSILON);
        assert!((v_ml.to_imp_gallons() - 0.021996).abs() < EPSILON);

        let v_us = Volume::from_us_gallons(1.0);
        assert!((v_us.to_us_gallons() - 1.0).abs() < EPSILON);
        assert!((v_us.to_liters() - 3.785411).abs() < EPSILON);
        assert!((v_us.to_ml() - 3785.411).abs() < EPSILON);
        assert!((v_us.to_imp_gallons() - 0.832674).abs() < EPSILON);

        let v_imp = Volume::from_imp_gallons(1.0);
        assert!((v_imp.to_imp_gallons() - 1.0).abs() < EPSILON);
        assert!((v_imp.to_us_gallons() - 1.20095).abs() < EPSILON);
        assert!((v_imp.to_liters() - 4.54609).abs() < EPSILON);
        assert!((v_imp.to_ml() - 4546.09).abs() < EPSILON);

        // Comparison
        let va = Volume::from_liters(1.0);
        let vb = Volume::from_liters(2.0);
        assert!(va < vb);
        assert!(vb > va);
        assert!(va <= vb);
        assert!(vb >= va);
        assert!(va != vb);
        assert_eq!(va, Volume::from_liters(1.0));
        assert!(va.partial_cmp(&vb) == Some(std::cmp::Ordering::Less));

        // zero is valid for every constructor
        assert!(std::panic::catch_unwind(|| Volume::from_liters(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Volume::from_ml(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Volume::from_us_gallons(0.0)).is_ok());
        assert!(std::panic::catch_unwind(|| Volume::from_imp_gallons(0.0)).is_ok());
    }

    #[test]
    #[should_panic]
    fn test_volume_negative_guard() {
        Volume::from_liters(-1.0);
    }

    #[test]
    #[should_panic]
    fn test_volume_nan_guard() {
        Volume::from_us_gallons(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_volume_inf_guard() {
        Volume::from_liters(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_volume_neg_inf_guard() {
        Volume::from_liters(f64::NEG_INFINITY);
    }

    #[test]
    fn test_volume_add_sub() {
        let v1 = Volume::from_liters(10.0);
        let v2 = Volume::from_liters(2.5);
        assert!(((v1 + v2).to_liters() - 12.5).abs() < 1e-9);
        assert!(((v1 - v2).to_liters() - 7.5).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_volume_sub_negative() {
        let _ = Volume::from_liters(2.0) - Volume::from_liters(5.0);
    }

    #[test]
    fn test_volume_compound_assignment() {
        let mut v = Volume::from_liters(10.0);
        v += Volume::from_liters(5.0);
        assert!((v.to_liters() - 15.0).abs() < 1e-9);
        v -= Volume::from_liters(2.0);
        assert!((v.to_liters() - 13.0).abs() < 1e-9);
    }

    #[test]
    fn test_volume_scalar_operations() {
        let v = Volume::from_liters(10.0);
        assert!(((v * 2.0).to_liters() - 20.0).abs() < 1e-9);
        assert!(((2.0 * v).to_liters() - 20.0).abs() < 1e-9);
        assert!(((v / 4.0).to_liters() - 2.5).abs() < 1e-9);
    }

    #[test]
    fn test_volume_scalar_compound_assignment() {
        let mut v = Volume::from_liters(10.0);
        v *= 2.0;
        assert!((v.to_liters() - 20.0).abs() < 1e-9);
        v /= 4.0;
        assert!((v.to_liters() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_volume_div_scalar_zero() {
        let _ = Volume::from_liters(10.0) / 0.0;
    }

    #[test]
    #[should_panic]
    fn test_volume_scalar_negative() {
        let _ = Volume::from_liters(10.0) * -1.0;
    }

    #[test]
    #[should_panic]
    fn test_volume_compound_scalar_negative() {
        let mut v = Volume::from_liters(10.0);
        v *= -1.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_volume_compound_div_scalar_zero() {
        let mut v = Volume::from_liters(10.0);
        v /= 0.0;
    }

    use unit_conversion::Time;

    #[test]
    fn test_time() {
        let t = Time::from_hours(1.0);
        assert_eq!(t.to_seconds(), 3600.0);
        assert_eq!(t.to_minutes(), 60.0);
        assert_eq!(t.to_hours(), 1.0);
        // Display test
        assert_eq!(format!("{}", t), format!("{} s", t.to_seconds()));

        // Use existing explicit constructors as defined in library or fallback to from_seconds if new isn't present
        let t_sec = Time::from_seconds(0.0);
        assert_eq!(t_sec.to_seconds(), 0.0);

        let t_min = Time::from_minutes(1.0);
        assert_eq!(t_min.to_seconds(), 60.0);

        // Comparison
        let ta = Time::from_seconds(10.0);
        let tb = Time::from_seconds(20.0);
        assert!(ta < tb);
        assert!(tb > ta);
        assert!(ta <= tb);
        assert!(tb >= ta);
        assert!(ta != tb);
        assert_eq!(ta, Time::from_seconds(10.0));
        assert!(ta.partial_cmp(&tb) == Some(std::cmp::Ordering::Less));
    }

    #[test]
    #[should_panic]
    fn test_time_nan() {
        let _ = Time::from_seconds(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_time_neg() {
        let _ = Time::from_seconds(-0.1);
    }

    #[test]
    #[should_panic]
    fn test_time_inf() {
        let _ = Time::from_seconds(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_time_neg_inf() {
        let _ = Time::from_seconds(f64::NEG_INFINITY);
    }

    #[test]
    fn test_time_compound_assignment() {
        let mut t = Time::from_seconds(60.0);
        t += Time::from_seconds(30.0);
        assert!((t.to_seconds() - 90.0).abs() < 1e-9);
        t -= Time::from_seconds(10.0);
        assert!((t.to_seconds() - 80.0).abs() < 1e-9);
    }

    #[test]
    fn test_time_scalar_compound_assignment() {
        let mut t = Time::from_seconds(10.0);
        t *= 2.0;
        assert!((t.to_seconds() - 20.0).abs() < 1e-9);
        t /= 4.0;
        assert!((t.to_seconds() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_time_compound_div_scalar_zero() {
        let mut t = Time::from_seconds(10.0);
        t /= 0.0;
    }

    #[test]
    #[should_panic]
    fn test_time_compound_sub_negative() {
        let mut t = Time::from_seconds(10.0);
        t -= Time::from_seconds(20.0);
    }

    use unit_conversion::Acceleration;

    #[test]
    fn test_acceleration_coverage() {
        let a = Acceleration::from_ms2(9.8);
        let s = a * Time::from_seconds(2.0);
        assert!((s.to_ms() - 19.6).abs() < 1e-9);
        // Display test
        assert_eq!(format!("{}", a), format!("{} m/s^2", a.to_ms2()));
        let _ = Acceleration::from_ms2(0.0);

        // Test Acceleration creation from Speed and Time
        let a_st = Acceleration::from_speed_and_time(Speed::from_ms(10.0), Time::from_seconds(2.0));
        assert!((a_st.to_ms2() - 5.0).abs() < 1e-9);

        // Comparison
        let aa = Acceleration::from_ms2(1.0);
        let ab = Acceleration::from_ms2(2.0);
        assert!(aa < ab);
        assert!(ab > aa);
        assert!(aa <= ab);
        assert!(ab >= aa);
        assert!(aa != ab);
        assert_eq!(aa, Acceleration::from_ms2(1.0));
        assert!(aa.partial_cmp(&ab) == Some(std::cmp::Ordering::Less));
    }

    #[test]
    #[should_panic]
    fn test_nan() {
        let _ = Acceleration::from_ms2(f64::NAN);
    }

    #[test]
    #[should_panic]
    fn test_inf(){
        let _ = Acceleration::from_ms2(f64::INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_neg_inf(){
        let _ = Acceleration::from_ms2(f64::NEG_INFINITY);
    }

    #[test]
    #[should_panic]
    fn test_time_guard() {
        let _ = Acceleration::from_ms2(9.8) * Time::from_seconds(-1.0);
    }

    #[test]
    fn test_acceleration_add_sub() {
        let a1 = Acceleration::from_ms2(10.0);
        let a2 = Acceleration::from_ms2(3.0);
        assert!(((a1 + a2).to_ms2() - 13.0).abs() < 1e-9);
        assert!(((a1 - a2).to_ms2() - 7.0).abs() < 1e-9);
        assert!(((a2 - a1).to_ms2() + 7.0).abs() < 1e-9);
    }

    #[test]
    fn test_acceleration_compound_assignment() {
        let mut a = Acceleration::from_ms2(10.0);
        a += Acceleration::from_ms2(5.0);
        assert!((a.to_ms2() - 15.0).abs() < 1e-9);
        a -= Acceleration::from_ms2(20.0);
        assert!((a.to_ms2() + 5.0).abs() < 1e-9);
    }

    #[test]
    fn test_acceleration_scalar_compound_assignment() {
        let mut a = Acceleration::from_ms2(10.0);
        a *= 2.0;
        assert!((a.to_ms2() - 20.0).abs() < 1e-9);
        a /= 4.0;
        assert!((a.to_ms2() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_acceleration_compound_div_scalar_zero() {
        let mut a = Acceleration::from_ms2(10.0);
        a /= 0.0;
    }

    // -- operator
    #[test]
    fn test_speed_mul_time() {
        let d = Speed::from_ms(10.0) * Time::from_seconds(5.0);
        assert!((d.to_meters() - 50.0).abs() < 1e-9); // C0
    }

    #[test]
    fn test_time_mul_speed() {
        let d = Time::from_seconds(5.0) * Speed::from_ms(10.0);
        assert!((d.to_meters() - 50.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_speed_mul_time_guard() {
        let _ = Speed::from_ms(10.0) * Time::from_seconds(-1.0);
    }

    #[test]
    fn test_accel_from_delta_speed() {
        let v1 = Speed::from_ms(20.0);
        let v2 = Speed::from_ms(0.0);
        let t = Time::from_seconds(5.0);
        let a = (v1 - v2) / t;
        assert!((a.to_ms2() - 4.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_accel_div_zero() {
        let _ = Speed::from_ms(20.0) / Time::from_seconds(0.0);
    }

    #[test]
    fn test_velocity_change() {
        let v = Speed::from_ms(10.0);
        let v_delta = Acceleration::from_ms2(2.0) * Time::from_seconds(5.0);
        let v2 = v + v_delta;
        assert!((v2.to_ms() - 20.0).abs() < 1e-9);

        // Test symmetric / commutative ops for Acceleration and Time
        let v_delta_sym = Time::from_seconds(5.0) * Acceleration::from_ms2(2.0);
        assert!((v_delta_sym.to_ms() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn test_speed_div_acceleration_to_time() {
        let time_res = Speed::from_ms(10.0) / Acceleration::from_ms2(2.0);
        assert!((time_res.to_seconds() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_speed_div_zero_acceleration_to_time() {
        let _ = Speed::from_ms(10.0) / Acceleration::from_ms2(0.0);
    }

    #[test]
    fn test_distance_div_time_equals_speed() {
        let d = Distance::from_meters(100.0);
        let t = Time::from_seconds(10.0);
        let speed = d / t;
        assert!((speed.to_ms() - 10.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_distance_div_zero_time() {
        let d = Distance::from_meters(100.0);
        let t = Time::from_seconds(0.0);
        let _ = d / t;
    }

    #[test]
    fn test_distance_div_speed_equals_time() {
        let d = Distance::from_meters(100.0);
        let s = Speed::from_ms(20.0);
        let time = d / s;
        assert!((time.to_seconds() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_distance_div_zero_speed() {
        let d = Distance::from_meters(100.0);
        let s = Speed::from_ms(0.0);
        let _ = d / s;
    }

    #[test]
    fn test_arithmetic_operations_add_sub() {
        let v1 = Speed::from_ms(30.0);
        let v2 = Speed::from_ms(10.0);
        assert!(((v1 - v2).to_ms() - 20.0).abs() < 1e-9);
        assert!(((v1 + v2).to_ms() - 40.0).abs() < 1e-9);

        let d1 = Distance::from_meters(150.0);
        let d2 = Distance::from_meters(50.0);
        assert!(((d1 - d2).to_meters() - 100.0).abs() < 1e-9);
        assert!(((d1 + d2).to_meters() - 200.0).abs() < 1e-9);

        let t1 = Time::from_seconds(40.0);
        let t2 = Time::from_seconds(15.0);
        assert!(((t1 - t2).to_seconds() - 25.0).abs() < 1e-9);
        assert!(((t1 + t2).to_seconds() - 55.0).abs() < 1e-9);

        let m1 = Mass::from_kg(10.0);
        let m2 = Mass::from_kg(4.0);
        assert!(((m1 - m2).to_kg() - 6.0).abs() < 1e-9);
        assert!(((m1 + m2).to_kg() - 14.0).abs() < 1e-9);
    }

    #[test]
    fn test_symmetric_multiplication() {
        let v = 2.0 * Speed::from_ms(5.0);
        assert!((v.to_ms() - 10.0).abs() < 1e-9);

        let d = 3.0 * Distance::from_meters(10.0);
        assert!((d.to_meters() - 30.0).abs() < 1e-9);

        let a = 1.5 * Acceleration::from_ms2(2.0);
        assert!((a.to_ms2() - 3.0).abs() < 1e-9);

        let m = Mass::from_kg(5.0) * 2.0;
        assert!((m.to_kg() - 10.0).abs() < 1e-9);
        let m_sym = 2.0 * Mass::from_kg(5.0);
        assert!((m_sym.to_kg() - 10.0).abs() < 1e-9);

        let v_right = Speed::from_ms(5.0) * 2.0;
        assert!((v_right.to_ms() - 10.0).abs() < 1e-9);

        let d_right = Distance::from_meters(10.0) * 3.0;
        assert!((d_right.to_meters() - 30.0).abs() < 1e-9);

        let a_right = Acceleration::from_ms2(2.0) * 1.5;
        assert!((a_right.to_ms2() - 3.0).abs() < 1e-9);
    }

    #[test]
    fn test_time_mul_scalar() {
        let t = Time::from_seconds(10.0);
        let t_mul = t * 2.0;
        assert!((t_mul.to_seconds() - 20.0).abs() < 1e-9);

        let t_sym = 2.0 * Time::from_seconds(10.0);
        assert!((t_sym.to_seconds() - 20.0).abs() < 1e-9);
    }

    #[test]
    fn test_speed_div_acceleration() {
        let v = Speed::from_ms(20.0);
        let a = Acceleration::from_ms2(5.0);
        let t = v / a;
        assert!((t.to_seconds() - 4.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Acceleration cannot be zero")]
    fn test_speed_div_zero_acceleration() {
        let _ = Speed::from_ms(20.0) / Acceleration::from_ms2(0.0);
    }

    #[test]
    fn test_distance_div_distance() {
        let d1 = Distance::from_meters(100.0);
        let d2 = Distance::from_meters(20.0);
        let ratio = d1 / d2;
        assert!((ratio - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Distance cannot be zero")]
    fn test_distance_div_zero_distance() {
        let _ = Distance::from_meters(100.0) / Distance::from_meters(0.0);
    }

    #[test]
    fn test_mass_div_mass() {
        let m1 = Mass::from_kg(50.0);
        let m2 = Mass::from_kg(10.0);
        let ratio = m1 / m2;
        assert!((ratio - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Mass cannot be zero")]
    fn test_mass_div_zero_mass() {
        let _ = Mass::from_kg(50.0) / Mass::from_kg(0.0);
    }

    #[test]
    fn test_pressure_div_pressure() {
        let p1 = Pressure::from_kpa(200.0);
        let p2 = Pressure::from_kpa(50.0);
        let ratio = p1 / p2;
        assert!((ratio - 4.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_pressure_div_zero_pressure() {
        let _ = Pressure::from_kpa(200.0) / Pressure::from_kpa(0.0);
    }

    #[test]
    fn test_power_div_power() {
        let p1 = Power::from_kw(150.0);
        let p2 = Power::from_kw(30.0);
        let ratio = p1 / p2;
        assert!((ratio - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_power_div_zero_power() {
        let _ = Power::from_kw(150.0) / Power::from_kw(0.0);
    }

    #[test]
    fn test_torque_div_torque() {
        let t1 = Torque::from_nm(100.0);
        let t2 = Torque::from_nm(25.0);
        let ratio = t1 / t2;
        assert!((ratio - 4.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_torque_div_zero_torque() {
        let _ = Torque::from_nm(100.0) / Torque::from_nm(0.0);
    }

    #[test]
    fn test_angle_div_angle() {
        let a1 = Angle::from_degrees(180.0);
        let a2 = Angle::from_degrees(45.0);
        let ratio = a1 / a2;
        assert!((ratio - 4.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic]
    fn test_angle_div_zero_angle() {
        let _ = Angle::from_degrees(180.0) / Angle::from_degrees(0.0);
    }

    // -- Added tests for scalar division and guards --
    #[test]
    fn test_scalar_division() {
        let s = Speed::from_ms(10.0) / 2.0;
        assert!((s.to_ms() - 5.0).abs() < 1e-9);

        let d = Distance::from_meters(100.0) / 4.0;
        assert!((d.to_meters() - 25.0).abs() < 1e-9);

        let t = Time::from_seconds(60.0) / 3.0;
        assert!((t.to_seconds() - 20.0).abs() < 1e-9);

        let a = Acceleration::from_ms2(10.0) / 2.0;
        assert!((a.to_ms2() - 5.0).abs() < 1e-9);

        let m = Mass::from_kg(10.0) / 2.0;
        assert!((m.to_kg() - 5.0).abs() < 1e-9);
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_speed_div_scalar_zero() {
        let _ = Speed::from_ms(10.0) / 0.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_distance_div_scalar_zero() {
        let _ = Distance::from_meters(100.0) / 0.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_time_div_scalar_zero() {
        let _ = Time::from_seconds(10.0) / 0.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_acceleration_div_scalar_zero() {
        let _ = Acceleration::from_ms2(10.0) / 0.0;
    }

    #[test]
    #[should_panic(expected = "Division by zero")]
    fn test_mass_div_scalar_zero() {
        let _ = Mass::from_kg(10.0) / 0.0;
    }

    // --- Sign policy
    #[test]
    fn test_sign_policy() {
        use std::panic::catch_unwind;
        use unit_conversion::{Acceleration, Angle, Distance, Efficiency, EvEfficiency,
                              Mass, Power, Pressure, Speed, Temperature, Time, Torque, Volume};
        // Non-negative quantities reject -1.
        assert!(catch_unwind(|| Speed::from_ms(-1.0)).is_err());
        assert!(catch_unwind(|| Mass::from_kg(-1.0)).is_err());
        assert!(catch_unwind(|| Distance::from_meters(-1.0)).is_err());
        assert!(catch_unwind(|| Pressure::from_kpa(-1.0)).is_err());
        assert!(catch_unwind(|| Volume::from_liters(-1.0)).is_err());
        assert!(catch_unwind(|| Time::from_seconds(-1.0)).is_err());
        // Zero and -0.0 are allowed.
        assert!(catch_unwind(|| Speed::from_ms(-0.0)).is_ok());
        // Strictly positive quantities reject 0 and -1.
        assert!(catch_unwind(|| Efficiency::from_kml(0.0)).is_err());
        assert!(catch_unwind(|| Efficiency::from_kml(-1.0)).is_err());
        assert!(catch_unwind(|| EvEfficiency::from_km_per_kwh(0.0)).is_err());
        assert!(catch_unwind(|| EvEfficiency::from_km_per_kwh(-1.0)).is_err());
        // Temperature lower bound is absolute zero.
        assert!(catch_unwind(|| Temperature::from_celsius(-273.15)).is_ok());
        assert!(catch_unwind(|| Temperature::from_celsius(-273.16)).is_err());
        // Signed quantities allow negative values.
        assert!((Acceleration::from_ms2(-9.8).to_ms2() - (-9.8)).abs() < 1e-9);
        assert!((Angle::from_degrees(-90.0).to_degrees() - (-90.0)).abs() < 1e-9);
        assert!((Power::from_kw(-1.0).to_kw() - (-1.0)).abs() < 1e-9);
        assert!((Torque::from_nm(-1.0).to_nm() - (-1.0)).abs() < 1e-9);
        // Arithmetic results follow the same policy.
        assert!(catch_unwind(|| Speed::from_ms(10.0) - Speed::from_ms(20.0)).is_err());
        assert!(((Acceleration::from_ms2(5.0) - Acceleration::from_ms2(10.0)).to_ms2() - (-5.0)).abs() < 1e-9);
    }

}
