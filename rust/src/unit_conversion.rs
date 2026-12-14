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

// Sign policy (identical in all language implementations, not configurable;
// see README "Sign policy"):
//   Non-negative (>= 0): Speed, Mass, Distance, Pressure, Power, Torque, Volume, Time, Energy, Voltage
//   Strictly positive (> 0): Efficiency, EvEfficiency
//   Lower-bounded: Temperature >= -273.15 C (absolute zero)
//   Signed (finite only): Acceleration, Angle, Current

// --- Speed

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Speed {
    ms: f64,
}

impl Speed {
    const KMH_TO_MS: f64 = 3.6;
    const MPH_TO_MS: f64 = 0.44704;

    fn new(value: f64) -> Self {
        if value.is_nan() || value < 0.0 || value.is_infinite() {
            panic!("Speed must be a non-negative finite number");
        }
        Self { ms: value }
    }

    pub fn from_ms(value: f64) -> Self {
        Self::new(value)
    }

    pub fn from_kmh(value: f64) -> Self {
        Self::new(value / Self::KMH_TO_MS)
    }

    pub fn from_mph(value: f64) -> Self {
        Self::new(value * Self::MPH_TO_MS)
    }

    pub fn to_kmh(&self) -> f64 {
        self.ms * Self::KMH_TO_MS
    }

    pub fn to_mph(&self) -> f64 {
        self.ms / Self::MPH_TO_MS
    }

    pub fn to_ms(&self) -> f64 {
        self.ms
    }

    pub fn compare_to(&self, other: &Speed) -> std::cmp::Ordering {
        self.ms.partial_cmp(&other.ms).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Speed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} m/s", self.ms)
    }
}


// --- Temperature

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Temperature {
    celsius: f64,
}

impl Temperature {
    const ABSOLUTE_ZERO_C: f64 = -273.15;
    const F_OFFSET: f64 = 32.0;
    const F_FACTOR: f64 = 1.8;
    const K_OFFSET: f64 = 273.15;

    fn new(c: f64) -> Self {
        if c.is_nan() || c < Self::ABSOLUTE_ZERO_C || c.is_infinite() {
            panic!("Below absolute zero or invalid value");
        }
        Self { celsius: c }
    }

    pub fn from_celsius(v: f64) -> Self { Self::new(v) }
    pub fn from_fahrenheit(v: f64) -> Self { Self::new( (v - Self::F_OFFSET) / Self::F_FACTOR ) }
    pub fn from_kelvin(v: f64) -> Self { Self::new(v - Self::K_OFFSET) }

    pub fn to_celsius(&self) -> f64 { self.celsius }
    pub fn to_fahrenheit(&self) -> f64 { self.celsius * Self::F_FACTOR + Self::F_OFFSET }
    pub fn to_kelvin(&self) -> f64 { self.celsius + Self::K_OFFSET }

    pub fn compare_to(&self, other: &Temperature) -> std::cmp::Ordering {
        self.celsius.partial_cmp(&other.celsius).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Temperature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} °C", self.celsius)
    }
}


// --- Mass

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Mass {
    kg: f64,
}

impl Mass {
    const G_TO_KG: f64 = 0.001;
    const LB_TO_KG: f64 = 0.45359237;
    const OZ_TO_KG: f64 = 0.028349523125;

    fn new(kg: f64) -> Self {
        if kg.is_nan() || kg < 0.0 || kg.is_infinite() {
            panic!("Mass must be a non-negative finite number");
        }
        Self { kg }
    }

    pub fn from_kg(v: f64) -> Self { Self::new(v) }
    pub fn from_gram(v: f64) -> Self { Self::new(v * Self::G_TO_KG) }
    pub fn from_lb(v: f64) -> Self { Self::new(v * Self::LB_TO_KG) }
    pub fn from_oz(v: f64) -> Self { Self::new(v * Self::OZ_TO_KG) }

    pub fn to_kg(&self) -> f64 { self.kg }
    pub fn to_gram(&self) -> f64 { self.kg / Self::G_TO_KG }
    pub fn to_lb(&self) -> f64 { self.kg / Self::LB_TO_KG }
    pub fn to_oz(&self) -> f64 { self.kg / Self::OZ_TO_KG }

    pub fn compare_to(&self, other: &Mass) -> std::cmp::Ordering {
        self.kg.partial_cmp(&other.kg).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Mass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} kg", self.kg)
    }
}


// --- Distance

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Distance {
    meters: f64,
}

impl Distance {
    const KM_TO_M: f64 = 1000.0;
    const MILE_TO_M: f64 = 1609.344;
    const FT_TO_M: f64 = 0.3048;
    const IN_TO_M: f64 = 0.0254;
    const MM_TO_M: f64 = 0.001;

    fn new(meters: f64) -> Self {
        if meters.is_nan() || meters < 0.0 || meters.is_infinite() { panic!("Invalid distance"); }
        Self { meters }
    }

    pub fn from_meters(v: f64) -> Self { Self::new( v ) }
    pub fn from_km(v: f64) -> Self { Self::new( v * Self::KM_TO_M ) }
    pub fn from_mile(v: f64) -> Self { Self::new( v * Self::MILE_TO_M ) }
    pub fn from_feet(v: f64) -> Self { Self::new( v * Self::FT_TO_M ) }
    pub fn from_inch(v: f64) -> Self { Self::new( v * Self::IN_TO_M ) }
    pub fn from_mm(v: f64) -> Self { Self::new(v * Self::MM_TO_M) }

    pub fn to_meters(&self) -> f64 { self.meters }
    pub fn to_km(&self) -> f64 { self.meters / Self::KM_TO_M }
    pub fn to_mile(&self) -> f64 { self.meters / Self::MILE_TO_M }
    pub fn to_feet(&self) -> f64 { self.meters / Self::FT_TO_M }
    pub fn to_inch(&self) -> f64 { self.meters / Self::IN_TO_M }
    pub fn to_mm(&self) -> f64 { self.meters / Self::MM_TO_M }

    pub fn compare_to(&self, other: &Distance) -> std::cmp::Ordering {
        self.meters.partial_cmp(&other.meters).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Distance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} m", self.meters)
    }
}


// --- Pressure

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Pressure {
    kpa: f64
}

impl Pressure {
    const BAR_TO_KPA: f64 = 100.0;
    const PSI_TO_KPA: f64 = 6.894757293168361;

    fn new(kpa: f64) -> Self {
        if kpa.is_nan() || kpa < 0.0 || kpa.is_infinite() {
            panic!("Pressure must be a non-negative finite number");
        }
        Self { kpa }
    }

    pub fn from_kpa(v: f64) -> Self { Self::new(v) }
    pub fn from_bar(v: f64) -> Self { Self::new(v * Self::BAR_TO_KPA) }
    pub fn from_psi(v: f64) -> Self { Self::new(v * Self::PSI_TO_KPA) }

    pub fn to_kpa(&self) -> f64 { self.kpa }
    pub fn to_bar(&self) -> f64 { self.kpa / Self::BAR_TO_KPA }
    pub fn to_psi(&self) -> f64 { self.kpa / Self::PSI_TO_KPA }

    pub fn compare_to(&self, other: &Pressure) -> std::cmp::Ordering {
        self.kpa.partial_cmp(&other.kpa).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Pressure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} kPa", self.kpa)
    }
}


// --- Power

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Power { kw: f64 }

impl Power {
    const PS_TO_KW: f64 = 0.73549875;
    const HP_TO_KW: f64 = 0.7456998715822702;

    fn new(v: f64) -> Self {
        if v.is_nan() || v < 0.0 || v.is_infinite() {
            panic!("Power must be a non-negative finite number");
        }
        Self { kw: v }
    }

    pub fn from_kw(v: f64) -> Self { Self::new(v) }
    pub fn from_ps(v: f64) -> Self { Self::new(v * Self::PS_TO_KW) }
    pub fn from_hp(v: f64) -> Self { Self::new(v * Self::HP_TO_KW) }

    pub fn to_kw(&self) -> f64 { self.kw }
    pub fn to_ps(&self) -> f64 { self.kw / Self::PS_TO_KW }
    pub fn to_hp(&self) -> f64 { self.kw / Self::HP_TO_KW }

    pub fn compare_to(&self, other: &Power) -> std::cmp::Ordering {
        self.kw.partial_cmp(&other.kw).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Power {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} kW", self.kw)
    }
}


// --- Torque

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Torque { nm: f64 }

impl Torque {
    const KGFM_TO_NM: f64 = 9.80665;
    const LBFT_TO_NM: f64 = 1.3558179483314003;

    fn new(nm: f64) -> Self {
        if nm.is_nan() || nm < 0.0 || nm.is_infinite() { panic!("Invalid torque"); }
        Self { nm }
    }

    pub fn from_nm(v: f64) -> Self { Self::new(v) }
    pub fn from_kgfm(v: f64) -> Self { Self::new(v * Self::KGFM_TO_NM) }
    pub fn from_lbft(v: f64) -> Self { Self::new(v * Self::LBFT_TO_NM ) }

    pub fn to_nm(&self) -> f64 { self.nm }
    pub fn to_kgfm(&self) -> f64 { self.nm / Self::KGFM_TO_NM }
    pub fn to_lbft(&self) -> f64 { self.nm / Self::LBFT_TO_NM }

    pub fn compare_to(&self, other: &Torque) -> std::cmp::Ordering {
        self.nm.partial_cmp(&other.nm).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Torque {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} Nm", self.nm)
    }
}


// --- Angle

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Angle { rad: f64 }

impl Angle {
    const DEG_TO_RAD: f64 = std::f64::consts::PI / 180.0;

    fn new(rad: f64) -> Self {
        if rad.is_nan() || rad.is_infinite() {
            panic!("Invalid Angle");
        }
        Self { rad }
    }

    pub fn from_radians(v: f64) -> Self { Self::new(v) }
    pub fn from_degrees(v: f64) -> Self { Self::new(v * Self::DEG_TO_RAD) }

    pub fn to_radians(&self) -> f64 { self.rad }
    pub fn to_degrees(&self) -> f64 { self.rad / Self::DEG_TO_RAD }

    pub fn normalized(&self) -> Self {
        let two_pi = 2.0 * std::f64::consts::PI;
        let mut r = self.rad % two_pi;
        if r < 0.0 {
            r += two_pi;
        }
        Self::new(r)
    }

    pub fn normalized_signed(&self) -> Self {
        let two_pi = 2.0 * std::f64::consts::PI;
        let mut r = (self.rad + std::f64::consts::PI) % two_pi;
        if r < 0.0 {
            r += two_pi;
        }
        r -= std::f64::consts::PI;
        Self::new(r)
    }

    pub fn compare_to(&self, other: &Angle) -> std::cmp::Ordering {
        self.rad.partial_cmp(&other.rad).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Angle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} rad", self.rad)
    }
}


// -- Efficiency

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Efficiency { kml: f64 }

impl Efficiency {
    const MPG_TO_KML: f64 = 0.425143707430272;
    const MPG_IMP_TO_KML: f64 = 0.3540061899346471;

    fn new(v: f64) -> Self {
        if v <= 0.0 || v.is_nan() || v.is_infinite() {
            panic!("Must be positive");
        }
        Self { kml: v }
    }

    pub fn from_kml(v: f64) -> Self { Self::new(v) }

    pub fn from_l100km(v: f64) -> Self {
        if !v.is_finite() || v <= 0.0 {
            panic!("L/100km must be finite and positive");
        }
        Self::new(100.0 / v)
    }

    pub fn from_mpg(v: f64) -> Self { Self::new(v * Self::MPG_TO_KML ) }
    pub fn from_mpg_us(v: f64) -> Self { Self::from_mpg(v) }
    pub fn from_mpg_imp(v: f64) -> Self { Self::new(v * Self::MPG_IMP_TO_KML ) }

    pub fn to_kml(&self) -> f64 { self.kml }
    pub fn to_l100km(&self) -> f64 { 100.0 / self.kml }
    pub fn to_mpg(&self) -> f64 { self.kml / Self::MPG_TO_KML }
    pub fn to_mpg_us(&self) -> f64 { self.to_mpg() }
    pub fn to_mpg_imp(&self) -> f64 { self.kml / Self::MPG_IMP_TO_KML }

    pub fn compare_to(&self, other: &Efficiency) -> std::cmp::Ordering {
        self.kml.partial_cmp(&other.kml).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Efficiency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} km/L", self.kml)
    }
}


// -- EvEfficiency

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct EvEfficiency { km_per_kwh: f64 }

impl EvEfficiency {
    const MILE_TO_KM: f64 = 1.609344;

    fn new(v: f64) -> Self {
        if v <= 0.0 || v.is_nan() || v.is_infinite() {
            panic!("Must be positive");
        }
        Self { km_per_kwh: v }
    }

    pub fn from_km_per_kwh(v: f64) -> Self { Self::new(v) }

    pub fn from_wh_per_km(v: f64) -> Self {
        if !v.is_finite() || v <= 0.0 {
            panic!("Wh/km must be finite and positive");
        }
        Self::new(1000.0 / v)
    }

    pub fn from_kwh_per_100km(v: f64) -> Self {
        if !v.is_finite() || v <= 0.0 {
            panic!("kWh/100km must be finite and positive");
        }
        Self::new(100.0 / v)
    }

    pub fn from_miles_per_kwh(v: f64) -> Self { Self::new(v * Self::MILE_TO_KM) }

    pub fn to_km_per_kwh(&self) -> f64 { self.km_per_kwh }
    pub fn to_wh_per_km(&self) -> f64 { 1000.0 / self.km_per_kwh }
    pub fn to_kwh_per_100km(&self) -> f64 { 100.0 / self.km_per_kwh }
    pub fn to_miles_per_kwh(&self) -> f64 { self.km_per_kwh / Self::MILE_TO_KM }

    pub fn compare_to(&self, other: &EvEfficiency) -> std::cmp::Ordering {
        self.km_per_kwh.partial_cmp(&other.km_per_kwh).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for EvEfficiency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} km/kWh", self.km_per_kwh)
    }
}

// --- Energy

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Energy { joules: f64 }

impl Energy {
    const WH_TO_JOULES: f64 = 3600.0;
    const KWH_TO_JOULES: f64 = 3600000.0;

    fn new(v: f64) -> Self {
        if v.is_nan() || v < 0.0 || v.is_infinite() {
            panic!("Energy must be a non-negative finite number");
        }
        Self { joules: v }
    }

    pub fn from_joules(v: f64) -> Self { Self::new(v) }
    pub fn from_wh(v: f64) -> Self { Self::new(v * Self::WH_TO_JOULES) }
    pub fn from_kwh(v: f64) -> Self { Self::new(v * Self::KWH_TO_JOULES) }

    pub fn to_joules(&self) -> f64 { self.joules }
    pub fn to_wh(&self) -> f64 { self.joules / Self::WH_TO_JOULES }
    pub fn to_kwh(&self) -> f64 { self.joules / Self::KWH_TO_JOULES }

    pub fn compare_to(&self, other: &Energy) -> std::cmp::Ordering {
        self.joules.partial_cmp(&other.joules).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Energy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} J", self.joules)
    }
}

// --- Voltage

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Voltage { volts: f64 }

impl Voltage {
    const MV_TO_VOLTS: f64 = 0.001;
    const KV_TO_VOLTS: f64 = 1000.0;

    fn new(v: f64) -> Self {
        if v.is_nan() || v < 0.0 || v.is_infinite() {
            panic!("Voltage must be a non-negative finite number");
        }
        Self { volts: v }
    }

    pub fn from_volts(v: f64) -> Self { Self::new(v) }
    pub fn from_millivolts(v: f64) -> Self { Self::new(v * Self::MV_TO_VOLTS) }
    pub fn from_kilovolts(v: f64) -> Self { Self::new(v * Self::KV_TO_VOLTS) }

    pub fn to_volts(&self) -> f64 { self.volts }
    pub fn to_millivolts(&self) -> f64 { self.volts / Self::MV_TO_VOLTS }
    pub fn to_kilovolts(&self) -> f64 { self.volts / Self::KV_TO_VOLTS }

    pub fn compare_to(&self, other: &Voltage) -> std::cmp::Ordering {
        self.volts.partial_cmp(&other.volts).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Voltage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} V", self.volts)
    }
}

// --- Current

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Current { amps: f64 }

impl Current {
    const MA_TO_AMPS: f64 = 0.001;

    fn new(v: f64) -> Self {
        if v.is_nan() || v.is_infinite() {
            panic!("Current must be a finite number");
        }
        Self { amps: v }
    }

    pub fn from_amps(v: f64) -> Self { Self::new(v) }
    pub fn from_milliamps(v: f64) -> Self { Self::new(v * Self::MA_TO_AMPS) }

    pub fn to_amps(&self) -> f64 { self.amps }
    pub fn to_milliamps(&self) -> f64 { self.amps / Self::MA_TO_AMPS }

    pub fn compare_to(&self, other: &Current) -> std::cmp::Ordering {
        self.amps.partial_cmp(&other.amps).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Current {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} A", self.amps)
    }
}

// --- Volume

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volume { liters: f64 }

impl Volume {
    const US_GAL: f64 = 3.785411784;
    const IMP_GAL: f64 = 4.54609;

    fn new(liters: f64) -> Self {
        if liters.is_nan() || liters < 0.0 || liters.is_infinite() {
            panic!("Volume must be a non-negative finite number");
        }
        Self { liters }
    }

    pub fn from_liters(v: f64) -> Self { Self::new(v) }
    pub fn from_ml(v: f64) -> Self { Self::new(v / 1000.0) }
    pub fn from_us_gallons(v: f64) -> Self { Self::new(v * Self::US_GAL) }
    pub fn from_imp_gallons(v: f64) -> Self { Self::new(v * Self::IMP_GAL) }

    pub fn to_liters(&self) -> f64 { self.liters }
    pub fn to_ml(&self) -> f64 { self.liters * 1000.0 }
    pub fn to_us_gallons(&self) -> f64 { self.liters / Self::US_GAL }
    pub fn to_imp_gallons(&self) -> f64 { self.liters / Self::IMP_GAL }

    pub fn compare_to(&self, other: &Volume) -> std::cmp::Ordering {
        self.liters.partial_cmp(&other.liters).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Volume {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} L", self.liters)
    }
}


// --- Time

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Time { s: f64 }

impl Time {
    pub fn new(s: f64) -> Self {
        if s.is_nan() || s < 0.0 || s.is_infinite() { panic!("Invalid Time"); }
        Self { s }
    }
    pub fn from_seconds(v: f64) -> Self { Self::new(v) }
    pub fn from_minutes(v: f64) -> Self { Self::new(v * 60.0) }
    pub fn from_hours(v: f64) -> Self { Self::new(v * 3600.0) }

    pub fn to_seconds(&self) -> f64 { self.s }
    pub fn to_minutes(&self) -> f64 { self.s / 60.0 }
    pub fn to_hours(&self) -> f64 { self.s / 3600.0 }

    pub fn compare_to(&self, other: &Time) -> std::cmp::Ordering {
        self.s.partial_cmp(&other.s).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Time {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} s", self.s)
    }
}


// --- Acceleration

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Acceleration { a: f64 }


impl Acceleration {
    fn new(a: f64) -> Self {
        if a.is_nan() || a.is_infinite() { panic!("Invalid Acceleration"); }
        Self { a }
    }
    pub fn from_speed_and_time(s: Speed, t: Time) -> Self {
        if t.to_seconds() == 0.0 { panic!("Time cannot be zero"); }
        Self::new(s.to_ms() / t.to_seconds())
    }
    pub fn from_ms2(a: f64) -> Self {
        Self::new(a)
    }

    pub fn to_ms2(&self) -> f64 { self.a }

    pub fn compare_to(&self, other: &Acceleration) -> std::cmp::Ordering {
        self.a.partial_cmp(&other.a).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl std::fmt::Display for Acceleration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} m/s^2", self.a)
    }
}


// --- Operators

// Acceleration * Time = Speed
// Energy Add / Sub
impl std::ops::Sub for Energy {
    type Output = Energy;
    fn sub(self, rhs: Energy) -> Self::Output {
        Energy::from_joules(self.to_joules() - rhs.to_joules())
    }
}

impl std::ops::Add for Energy {
    type Output = Energy;
    fn add(self, rhs: Energy) -> Self::Output {
        Energy::from_joules(self.to_joules() + rhs.to_joules())
    }
}

// Energy * Scalar
impl std::ops::Mul<f64> for Energy {
    type Output = Energy;
    fn mul(self, rhs: f64) -> Self::Output {
        Energy::from_joules(self.to_joules() * rhs)
    }
}

impl std::ops::Mul<Energy> for f64 {
    type Output = Energy;
    fn mul(self, rhs: Energy) -> Self::Output {
        rhs * self
    }
}

// Energy / Scalar
impl std::ops::Div<f64> for Energy {
    type Output = Energy;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Energy::from_joules(self.to_joules() / rhs)
    }
}

// Energy / Energy = Scalar (f64)
impl std::ops::Div<Energy> for Energy {
    type Output = f64;
    fn div(self, rhs: Energy) -> Self::Output {
        if rhs.to_joules() == 0.0 {
            panic!("Energy cannot be zero");
        }
        self.to_joules() / rhs.to_joules()
    }
}

// Power * Time = Energy
impl std::ops::Mul<Time> for Power {
    type Output = Energy;
    fn mul(self, rhs: Time) -> Self::Output {
        Energy::from_joules(self.to_kw() * 1000.0 * rhs.to_seconds())
    }
}

impl std::ops::Mul<Power> for Time {
    type Output = Energy;
    fn mul(self, rhs: Power) -> Self::Output {
        rhs * self
    }
}

// Energy / Power = Time
impl std::ops::Div<Power> for Energy {
    type Output = Time;
    fn div(self, rhs: Power) -> Self::Output {
        if rhs.to_kw() == 0.0 {
            panic!("Power cannot be zero");
        }
        Time::from_seconds(self.to_joules() / (rhs.to_kw() * 1000.0))
    }
}

// Energy / Time = Power
impl std::ops::Div<Time> for Energy {
    type Output = Power;
    fn div(self, rhs: Time) -> Self::Output {
        if rhs.to_seconds() == 0.0 {
            panic!("Time cannot be zero");
        }
        Power::from_kw(self.to_joules() / rhs.to_seconds() / 1000.0)
    }
}

// Energy * EvEfficiency = Distance
impl std::ops::Mul<EvEfficiency> for Energy {
    type Output = Distance;
    fn mul(self, rhs: EvEfficiency) -> Self::Output {
        Distance::from_meters(self.to_kwh() * rhs.to_km_per_kwh() * 1000.0)
    }
}

impl std::ops::Mul<Energy> for EvEfficiency {
    type Output = Distance;
    fn mul(self, rhs: Energy) -> Self::Output {
        rhs * self
    }
}

// Distance / EvEfficiency = Energy
impl std::ops::Div<EvEfficiency> for Distance {
    type Output = Energy;
    fn div(self, rhs: EvEfficiency) -> Self::Output {
        Energy::from_joules(self.to_km() / rhs.to_km_per_kwh() * 3600000.0)
    }
}

// Distance / Energy = EvEfficiency
impl std::ops::Div<Energy> for Distance {
    type Output = EvEfficiency;
    fn div(self, rhs: Energy) -> Self::Output {
        if rhs.to_joules() == 0.0 {
            panic!("Energy cannot be zero");
        }
        EvEfficiency::from_km_per_kwh(self.to_km() / rhs.to_kwh())
    }
}

// Voltage Add / Sub
impl std::ops::Sub for Voltage {
    type Output = Voltage;
    fn sub(self, rhs: Voltage) -> Self::Output {
        Voltage::from_volts(self.to_volts() - rhs.to_volts())
    }
}

impl std::ops::Add for Voltage {
    type Output = Voltage;
    fn add(self, rhs: Voltage) -> Self::Output {
        Voltage::from_volts(self.to_volts() + rhs.to_volts())
    }
}

// Voltage * Scalar
impl std::ops::Mul<f64> for Voltage {
    type Output = Voltage;
    fn mul(self, rhs: f64) -> Self::Output {
        Voltage::from_volts(self.to_volts() * rhs)
    }
}

impl std::ops::Mul<Voltage> for f64 {
    type Output = Voltage;
    fn mul(self, rhs: Voltage) -> Self::Output {
        rhs * self
    }
}

// Voltage / Scalar
impl std::ops::Div<f64> for Voltage {
    type Output = Voltage;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Voltage::from_volts(self.to_volts() / rhs)
    }
}

// Voltage / Voltage = Scalar (f64)
impl std::ops::Div<Voltage> for Voltage {
    type Output = f64;
    fn div(self, rhs: Voltage) -> Self::Output {
        if rhs.to_volts() == 0.0 {
            panic!("Voltage cannot be zero");
        }
        self.to_volts() / rhs.to_volts()
    }
}

// Current Add / Sub
impl std::ops::Sub for Current {
    type Output = Current;
    fn sub(self, rhs: Current) -> Self::Output {
        Current::from_amps(self.to_amps() - rhs.to_amps())
    }
}

impl std::ops::Add for Current {
    type Output = Current;
    fn add(self, rhs: Current) -> Self::Output {
        Current::from_amps(self.to_amps() + rhs.to_amps())
    }
}

// Current * Scalar
impl std::ops::Mul<f64> for Current {
    type Output = Current;
    fn mul(self, rhs: f64) -> Self::Output {
        Current::from_amps(self.to_amps() * rhs)
    }
}

impl std::ops::Mul<Current> for f64 {
    type Output = Current;
    fn mul(self, rhs: Current) -> Self::Output {
        rhs * self
    }
}

// Current / Scalar
impl std::ops::Div<f64> for Current {
    type Output = Current;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Current::from_amps(self.to_amps() / rhs)
    }
}

// Current / Current = Scalar (f64)
impl std::ops::Div<Current> for Current {
    type Output = f64;
    fn div(self, rhs: Current) -> Self::Output {
        if rhs.to_amps() == 0.0 {
            panic!("Current cannot be zero");
        }
        self.to_amps() / rhs.to_amps()
    }
}

// Voltage * Current = Power
impl std::ops::Mul<Current> for Voltage {
    type Output = Power;
    fn mul(self, rhs: Current) -> Self::Output {
        Power::from_kw(self.to_volts() * rhs.to_amps() / 1000.0)
    }
}

impl std::ops::Mul<Voltage> for Current {
    type Output = Power;
    fn mul(self, rhs: Voltage) -> Self::Output {
        rhs * self
    }
}

// Power / Voltage = Current
impl std::ops::Div<Voltage> for Power {
    type Output = Current;
    fn div(self, rhs: Voltage) -> Self::Output {
        if rhs.to_volts() == 0.0 {
            panic!("Voltage cannot be zero");
        }
        Current::from_amps(self.to_kw() * 1000.0 / rhs.to_volts())
    }
}

// Power / Current = Voltage
impl std::ops::Div<Current> for Power {
    type Output = Voltage;
    fn div(self, rhs: Current) -> Self::Output {
        if rhs.to_amps() == 0.0 {
            panic!("Current cannot be zero");
        }
        Voltage::from_volts(self.to_kw() * 1000.0 / rhs.to_amps())
    }
}

impl std::ops::Mul<Time> for Acceleration {
    type Output = Speed;
    fn mul(self, rhs: Time) -> Self::Output {
        Speed::from_ms(self.to_ms2() * rhs.to_seconds())
    }
}

impl std::ops::Mul<Acceleration> for Time {
    type Output = Speed;
    fn mul(self, rhs: Acceleration) -> Self::Output {
        rhs * self
    }
}

// Speed * Time = Distance
impl std::ops::Mul<Time> for Speed {
    type Output = Distance;
    fn mul(self, rhs: Time) -> Self::Output {
        Distance::from_meters(self.to_ms() * rhs.to_seconds())
    }
}

impl std::ops::Mul<Speed> for Time {
    type Output = Distance;
    fn mul(self, rhs: Speed) -> Self::Output {
        rhs * self
    }
}

// Distance / Time = Speed
impl std::ops::Div<Time> for Distance {
    type Output = Speed;
    fn div(self, rhs: Time) -> Self::Output {
        if rhs.to_seconds() == 0.0 {
            panic!("Time cannot be zero");
        }
        Speed::from_ms(self.to_meters() / rhs.to_seconds())
    }
}

// Distance / Speed = Time
impl std::ops::Div<Speed> for Distance {
    type Output = Time;
    fn div(self, rhs: Speed) -> Self::Output {
        if rhs.to_ms() == 0.0 {
            panic!("Speed cannot be zero");
        }
        Time::new(self.to_meters() / rhs.to_ms())
    }
}

// Mass Add / Sub
impl std::ops::Sub for Mass {
    type Output = Mass;
    fn sub(self, rhs: Mass) -> Self::Output {
        Mass::from_kg(self.to_kg() - rhs.to_kg())
    }
}

impl std::ops::Add for Mass {
    type Output = Mass;
    fn add(self, rhs: Mass) -> Self::Output {
        Mass::from_kg(self.to_kg() + rhs.to_kg())
    }
}

// Acceleration Add / Sub
impl std::ops::Sub for Acceleration {
    type Output = Acceleration;
    fn sub(self, rhs: Acceleration) -> Self::Output {
        Acceleration::from_ms2(self.to_ms2() - rhs.to_ms2())
    }
}

impl std::ops::Add for Acceleration {
    type Output = Acceleration;
    fn add(self, rhs: Acceleration) -> Self::Output {
        Acceleration::from_ms2(self.to_ms2() + rhs.to_ms2())
    }
}

// Pressure Add / Sub
impl std::ops::Sub for Pressure {
    type Output = Pressure;
    fn sub(self, rhs: Pressure) -> Self::Output {
        Pressure::from_kpa(self.to_kpa() - rhs.to_kpa())
    }
}

impl std::ops::Add for Pressure {
    type Output = Pressure;
    fn add(self, rhs: Pressure) -> Self::Output {
        Pressure::from_kpa(self.to_kpa() + rhs.to_kpa())
    }
}

// Power Add / Sub
impl std::ops::Sub for Power {
    type Output = Power;
    fn sub(self, rhs: Power) -> Self::Output {
        Power::from_kw(self.to_kw() - rhs.to_kw())
    }
}

impl std::ops::Add for Power {
    type Output = Power;
    fn add(self, rhs: Power) -> Self::Output {
        Power::from_kw(self.to_kw() + rhs.to_kw())
    }
}

// Torque Add / Sub
impl std::ops::Sub for Torque {
    type Output = Torque;
    fn sub(self, rhs: Torque) -> Self::Output {
        Torque::from_nm(self.to_nm() - rhs.to_nm())
    }
}

impl std::ops::Add for Torque {
    type Output = Torque;
    fn add(self, rhs: Torque) -> Self::Output {
        Torque::from_nm(self.to_nm() + rhs.to_nm())
    }
}

// Angle Add / Sub
impl std::ops::Sub for Angle {
    type Output = Angle;
    fn sub(self, rhs: Angle) -> Self::Output {
        Angle::from_radians(self.to_radians() - rhs.to_radians())
    }
}

impl std::ops::Add for Angle {
    type Output = Angle;
    fn add(self, rhs: Angle) -> Self::Output {
        Angle::from_radians(self.to_radians() + rhs.to_radians())
    }
}

// Volume Add / Sub
impl std::ops::Sub for Volume {
    type Output = Volume;
    fn sub(self, rhs: Volume) -> Self::Output {
        Volume::from_liters(self.to_liters() - rhs.to_liters())
    }
}

impl std::ops::Add for Volume {
    type Output = Volume;
    fn add(self, rhs: Volume) -> Self::Output {
        Volume::from_liters(self.to_liters() + rhs.to_liters())
    }
}

// Speed Add / Sub
impl std::ops::Sub for Speed {
    type Output = Speed;
    fn sub(self, rhs: Speed) -> Self::Output {
        Speed::from_ms(self.to_ms() - rhs.to_ms())
    }
}

impl std::ops::Add for Speed {
    type Output = Speed;
    fn add(self, rhs: Speed) -> Self::Output {
        Speed::from_ms(self.to_ms() + rhs.to_ms())
    }
}

// Distance Add / Sub
impl std::ops::Sub for Distance {
    type Output = Distance;
    fn sub(self, rhs: Distance) -> Self::Output {
        Distance::from_meters(self.to_meters() - rhs.to_meters())
    }
}

impl std::ops::Add for Distance {
    type Output = Distance;
    fn add(self, rhs: Distance) -> Self::Output {
        Distance::from_meters(self.to_meters() + rhs.to_meters())
    }
}

// Time Add / Sub
impl std::ops::Sub for Time {
    type Output = Time;
    fn sub(self, rhs: Time) -> Self::Output {
        Time::new(self.to_seconds() - rhs.to_seconds())
    }
}

impl std::ops::Add for Time {
    type Output = Time;
    fn add(self, rhs: Time) -> Self::Output {
        Time::new(self.to_seconds() + rhs.to_seconds())
    }
}

// Speed / Time = Acceleration
impl std::ops::Div<Time> for Speed {
    type Output = Acceleration;
    fn div(self, rhs: Time) -> Self::Output {
        if rhs.to_seconds() == 0.0 {
            panic!("Division by zero");
        }
        Acceleration::new(self.to_ms() / rhs.to_seconds())
    }
}

// --- Scalar multiplication for all types

impl std::ops::Mul<f64> for Speed {
    type Output = Speed;
    fn mul(self, rhs: f64) -> Self::Output {
        Speed::from_ms(self.to_ms() * rhs)
    }
}

impl std::ops::Mul<Speed> for f64 {
    type Output = Speed;
    fn mul(self, rhs: Speed) -> Self::Output {
        rhs * self
    }
}

impl std::ops::Mul<f64> for Distance {
    type Output = Distance;
    fn mul(self, rhs: f64) -> Self::Output {
        Distance::from_meters(self.to_meters() * rhs)
    }
}

impl std::ops::Mul<Distance> for f64 {
    type Output = Distance;
    fn mul(self, rhs: Distance) -> Self::Output {
        rhs * self
    }
}

impl std::ops::Mul<f64> for Mass {
    type Output = Mass;
    fn mul(self, rhs: f64) -> Self::Output {
        Mass::from_kg(self.to_kg() * rhs)
    }
}

impl std::ops::Mul<Mass> for f64 {
    type Output = Mass;
    fn mul(self, rhs: Mass) -> Self::Output {
        rhs * self
    }
}

impl std::ops::Mul<f64> for Acceleration {
    type Output = Acceleration;
    fn mul(self, rhs: f64) -> Self::Output {
        Acceleration::new(self.to_ms2() * rhs)
    }
}

impl std::ops::Mul<Acceleration> for f64 {
    type Output = Acceleration;
    fn mul(self, rhs: Acceleration) -> Self::Output {
        rhs * self
    }
}

// Pressure * Scalar
impl std::ops::Mul<f64> for Pressure {
    type Output = Pressure;
    fn mul(self, rhs: f64) -> Self::Output {
        Pressure::from_kpa(self.to_kpa() * rhs)
    }
}

impl std::ops::Mul<Pressure> for f64 {
    type Output = Pressure;
    fn mul(self, rhs: Pressure) -> Self::Output {
        rhs * self
    }
}

// Power * Scalar
impl std::ops::Mul<f64> for Power {
    type Output = Power;
    fn mul(self, rhs: f64) -> Self::Output {
        Power::from_kw(self.to_kw() * rhs)
    }
}

impl std::ops::Mul<Power> for f64 {
    type Output = Power;
    fn mul(self, rhs: Power) -> Self::Output {
        rhs * self
    }
}

// Torque * Scalar
impl std::ops::Mul<f64> for Torque {
    type Output = Torque;
    fn mul(self, rhs: f64) -> Self::Output {
        Torque::from_nm(self.to_nm() * rhs)
    }
}

impl std::ops::Mul<Torque> for f64 {
    type Output = Torque;
    fn mul(self, rhs: Torque) -> Self::Output {
        rhs * self
    }
}

// Angle * Scalar
impl std::ops::Mul<f64> for Angle {
    type Output = Angle;
    fn mul(self, rhs: f64) -> Self::Output {
        Angle::from_radians(self.to_radians() * rhs)
    }
}

impl std::ops::Mul<Angle> for f64 {
    type Output = Angle;
    fn mul(self, rhs: Angle) -> Self::Output {
        rhs * self
    }
}

// Efficiency * Scalar
impl std::ops::Mul<f64> for Efficiency {
    type Output = Efficiency;
    fn mul(self, rhs: f64) -> Self::Output {
        Efficiency::from_kml(self.to_kml() * rhs)
    }
}

impl std::ops::Mul<Efficiency> for f64 {
    type Output = Efficiency;
    fn mul(self, rhs: Efficiency) -> Self::Output {
        rhs * self
    }
}

// EvEfficiency * Scalar
impl std::ops::Mul<f64> for EvEfficiency {
    type Output = EvEfficiency;
    fn mul(self, rhs: f64) -> Self::Output {
        EvEfficiency::from_km_per_kwh(self.to_km_per_kwh() * rhs)
    }
}

impl std::ops::Mul<EvEfficiency> for f64 {
    type Output = EvEfficiency;
    fn mul(self, rhs: EvEfficiency) -> Self::Output {
        rhs * self
    }
}

// Volume * Scalar
impl std::ops::Mul<f64> for Volume {
    type Output = Volume;
    fn mul(self, rhs: f64) -> Self::Output {
        Volume::from_liters(self.to_liters() * rhs)
    }
}

impl std::ops::Mul<Volume> for f64 {
    type Output = Volume;
    fn mul(self, rhs: Volume) -> Self::Output {
        rhs * self
    }
}

// Time * Scalar
impl std::ops::Mul<f64> for Time {
    type Output = Time;
    fn mul(self, rhs: f64) -> Self::Output {
        Time::new(self.to_seconds() * rhs)
    }
}

impl std::ops::Mul<Time> for f64 {
    type Output = Time;
    fn mul(self, rhs: Time) -> Self::Output {
        rhs * self
    }
}


// Temperature +/- Temperature
impl std::ops::Add for Temperature {
    type Output = Temperature;

    fn add(self, delta_c: Temperature) -> Self::Output {
        Temperature::from_celsius(self.to_celsius() + delta_c.to_celsius())
    }
}

impl std::ops::Sub for Temperature {
    type Output = Temperature;

    fn sub(self, delta_c: Temperature) -> Self::Output {
        Temperature::from_celsius(self.to_celsius() - delta_c.to_celsius())
    }
}


// --- Scalar division for all types

impl std::ops::Div<f64> for Speed {
    type Output = Speed;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Speed::from_ms(self.to_ms() / rhs)
    }
}

impl std::ops::Div<f64> for Distance {
    type Output = Distance;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Distance::from_meters(self.to_meters() / rhs)
    }
}

impl std::ops::Div<f64> for Time {
    type Output = Time;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Time::new(self.to_seconds() / rhs)
    }
}

impl std::ops::Div<f64> for Acceleration {
    type Output = Acceleration;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Acceleration::new(self.to_ms2() / rhs)
    }
}

impl std::ops::Div<f64> for Mass {
    type Output = Mass;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Mass::from_kg(self.to_kg() / rhs)
    }
}

// Pressure / Scalar
impl std::ops::Div<f64> for Pressure {
    type Output = Pressure;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Pressure::from_kpa(self.to_kpa() / rhs)
    }
}

// Power / Scalar
impl std::ops::Div<f64> for Power {
    type Output = Power;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Power::from_kw(self.to_kw() / rhs)
    }
}

// Torque / Scalar
impl std::ops::Div<f64> for Torque {
    type Output = Torque;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Torque::from_nm(self.to_nm() / rhs)
    }
}

// Angle / Scalar
impl std::ops::Div<f64> for Angle {
    type Output = Angle;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Angle::from_radians(self.to_radians() / rhs)
    }
}

// Efficiency / Scalar
impl std::ops::Div<f64> for Efficiency {
    type Output = Efficiency;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Efficiency::from_kml(self.to_kml() / rhs)
    }
}

// EvEfficiency / Scalar
impl std::ops::Div<f64> for EvEfficiency {
    type Output = EvEfficiency;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        EvEfficiency::from_km_per_kwh(self.to_km_per_kwh() / rhs)
    }
}

// Volume / Scalar
impl std::ops::Div<f64> for Volume {
    type Output = Volume;
    fn div(self, rhs: f64) -> Self::Output {
        if rhs == 0.0 { panic!("Division by zero"); }
        Volume::from_liters(self.to_liters() / rhs)
    }
}

// Speed / Acceleration = Time
impl std::ops::Div<Acceleration> for Speed {
    type Output = Time;
    fn div(self, rhs: Acceleration) -> Self::Output {
        if rhs.to_ms2() == 0.0 {
            panic!("Acceleration cannot be zero");
        }
        Time::new(self.to_ms() / rhs.to_ms2())
    }
}

// --- Compound assignment for same-dimension arithmetic

impl std::ops::AddAssign for Speed {
    fn add_assign(&mut self, rhs: Speed) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Speed {
    fn sub_assign(&mut self, rhs: Speed) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Distance {
    fn add_assign(&mut self, rhs: Distance) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Distance {
    fn sub_assign(&mut self, rhs: Distance) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Time {
    fn add_assign(&mut self, rhs: Time) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Time {
    fn sub_assign(&mut self, rhs: Time) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Mass {
    fn add_assign(&mut self, rhs: Mass) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Mass {
    fn sub_assign(&mut self, rhs: Mass) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Acceleration {
    fn add_assign(&mut self, rhs: Acceleration) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Acceleration {
    fn sub_assign(&mut self, rhs: Acceleration) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Pressure {
    fn add_assign(&mut self, rhs: Pressure) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Pressure {
    fn sub_assign(&mut self, rhs: Pressure) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Power {
    fn add_assign(&mut self, rhs: Power) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Power {
    fn sub_assign(&mut self, rhs: Power) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Torque {
    fn add_assign(&mut self, rhs: Torque) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Torque {
    fn sub_assign(&mut self, rhs: Torque) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Angle {
    fn add_assign(&mut self, rhs: Angle) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Angle {
    fn sub_assign(&mut self, rhs: Angle) {
        *self = *self - rhs;
    }
}

impl std::ops::AddAssign for Volume {
    fn add_assign(&mut self, rhs: Volume) {
        *self = *self + rhs;
    }
}

impl std::ops::SubAssign for Volume {
    fn sub_assign(&mut self, rhs: Volume) {
        *self = *self - rhs;
    }
}

// --- Compound scalar assignment

impl std::ops::MulAssign<f64> for Speed {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Speed {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Distance {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Distance {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Acceleration {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Acceleration {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Time {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Time {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Mass {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Mass {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Pressure {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Pressure {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Power {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Power {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Torque {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Torque {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Angle {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Angle {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Volume {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Volume {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for Efficiency {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for Efficiency {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}

impl std::ops::MulAssign<f64> for EvEfficiency {
    fn mul_assign(&mut self, rhs: f64) {
        *self = *self * rhs;
    }
}

impl std::ops::DivAssign<f64> for EvEfficiency {
    fn div_assign(&mut self, rhs: f64) {
        *self = *self / rhs;
    }
}


// Distance / Distance = Scalar (f64)
impl std::ops::Div<Distance> for Distance {
    type Output = f64;
    fn div(self, rhs: Distance) -> Self::Output {
        if rhs.to_meters() == 0.0 {
            panic!("Distance cannot be zero");
        }
        self.to_meters() / rhs.to_meters()
    }
}

// Mass / Mass = Scalar (f64)
impl std::ops::Div<Mass> for Mass {
    type Output = f64;
    fn div(self, rhs: Mass) -> Self::Output {
        if rhs.to_kg() == 0.0 {
            panic!("Mass cannot be zero");
        }
        self.to_kg() / rhs.to_kg()
    }
}

// Pressure / Pressure = Scalar (f64)
impl std::ops::Div<Pressure> for Pressure {
    type Output = f64;
    fn div(self, rhs: Pressure) -> Self::Output {
        if rhs.to_kpa() == 0.0 {
            panic!("Pressure cannot be zero");
        }
        self.to_kpa() / rhs.to_kpa()
    }
}

// Power / Power = Scalar (f64)
impl std::ops::Div<Power> for Power {
    type Output = f64;
    fn div(self, rhs: Power) -> Self::Output {
        if rhs.to_kw() == 0.0 {
            panic!("Power cannot be zero");
        }
        self.to_kw() / rhs.to_kw()
    }
}

// Torque / Torque = Scalar (f64)
impl std::ops::Div<Torque> for Torque {
    type Output = f64;
    fn div(self, rhs: Torque) -> Self::Output {
        if rhs.to_nm() == 0.0 {
            panic!("Torque cannot be zero");
        }
        self.to_nm() / rhs.to_nm()
    }
}

// Angle / Angle = Scalar (f64)
impl std::ops::Div<Angle> for Angle {
    type Output = f64;
    fn div(self, rhs: Angle) -> Self::Output {
        if rhs.to_radians() == 0.0 {
            panic!("Angle cannot be zero");
        }
        self.to_radians() / rhs.to_radians()
    }
}

// Speed / Speed = Scalar (f64)
impl std::ops::Div<Speed> for Speed {
    type Output = f64;
    fn div(self, rhs: Speed) -> Self::Output {
        if rhs.to_ms() == 0.0 {
            panic!("Speed cannot be zero");
        }
        self.to_ms() / rhs.to_ms()
    }
}

// Time / Time = Scalar (f64)
impl std::ops::Div<Time> for Time {
    type Output = f64;
    fn div(self, rhs: Time) -> Self::Output {
        if rhs.to_seconds() == 0.0 {
            panic!("Time cannot be zero");
        }
        self.to_seconds() / rhs.to_seconds()
    }
}

// Volume / Volume = Scalar (f64)
impl std::ops::Div<Volume> for Volume {
    type Output = f64;
    fn div(self, rhs: Volume) -> Self::Output {
        if rhs.to_liters() == 0.0 {
            panic!("Volume cannot be zero");
        }
        self.to_liters() / rhs.to_liters()
    }
}

// Acceleration / Acceleration = Scalar (f64)
impl std::ops::Div<Acceleration> for Acceleration {
    type Output = f64;
    fn div(self, rhs: Acceleration) -> Self::Output {
        if rhs.to_ms2() == 0.0 {
            panic!("Acceleration cannot be zero");
        }
        self.to_ms2() / rhs.to_ms2()
    }
}

// Efficiency / Efficiency = Scalar (f64)
impl std::ops::Div<Efficiency> for Efficiency {
    type Output = f64;
    fn div(self, rhs: Efficiency) -> Self::Output {
        if rhs.to_kml() == 0.0 {
            panic!("Efficiency cannot be zero");
        }
        self.to_kml() / rhs.to_kml()
    }
}

// EvEfficiency / EvEfficiency = Scalar (f64)
impl std::ops::Div<EvEfficiency> for EvEfficiency {
    type Output = f64;
    fn div(self, rhs: EvEfficiency) -> Self::Output {
        if rhs.to_km_per_kwh() == 0.0 {
            panic!("EvEfficiency cannot be zero");
        }
        self.to_km_per_kwh() / rhs.to_km_per_kwh()
    }
}
