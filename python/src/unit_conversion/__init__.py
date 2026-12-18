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

# Sign policy (identical in all language implementations, not configurable;
# see README "Sign policy"):
#   Non-negative (>= 0): Speed, Mass, Distance, Pressure, Power, Torque, Volume, Time, Energy, Voltage
#   Strictly positive (> 0): Efficiency, EvEfficiency
#   Lower-bounded: Temperature >= -273.15 C (absolute zero)
#   Signed (finite only): Acceleration, Angle, Current

import math
from functools import total_ordering


@total_ordering
class Speed:
    KMH_TO_MS = 3.6
    MPH_TO_MS = 0.44704

    def __init__(self, ms: float):
        if math.isnan(ms) or math.isinf(ms) or ms < 0:
            raise ValueError("Speed must be a non-negative finite number")
        self._ms = ms

    @classmethod
    def from_ms(cls, value: float):
        return cls(value)

    @classmethod
    def from_kmh(cls, value: float):
        if math.isnan(value) or math.isinf(value):
            raise ValueError("Speed must be a finite number")
        return cls(value / cls.KMH_TO_MS)

    @classmethod
    def from_mph(cls, value: float):
        if math.isnan(value) or math.isinf(value):
            raise ValueError("Speed must be a finite number")
        return cls(value * cls.MPH_TO_MS)

    @property
    def to_kmh(self) -> float:
        return self._ms * self.KMH_TO_MS

    @property
    def to_mph(self) -> float:
        return self._ms / self.MPH_TO_MS

    @property
    def to_ms(self) -> float:
        return self._ms

    def compare_to(self, other: 'Speed') -> int:
        if not isinstance(other, Speed):
            raise TypeError("Comparison requires a Speed instance")
        if self._ms < other._ms:
            return -1
        elif self._ms > other._ms:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Speed):
            return NotImplemented
        return self._ms == other._ms

    def __lt__(self, other):
        if not isinstance(other, Speed):
            return NotImplemented
        return self._ms < other._ms

    def __sub__(self, other: 'Speed') -> 'Speed':
        if not isinstance(other, Speed):
            return NotImplemented
        return Speed.from_ms(self.to_ms - other.to_ms)

    def __add__(self, other: 'Speed') -> 'Speed':
        if not isinstance(other, Speed):
            return NotImplemented
        return Speed.from_ms(self.to_ms + other.to_ms)

    def __truediv__(self, other):
        if isinstance(other, Time):
            if other.to_seconds == 0:
                raise ValueError("Time cannot be zero")
            return Acceleration.from_ms2(self.to_ms / other.to_seconds)
        elif isinstance(other, Acceleration):
            if other.to_ms2 == 0:
                raise ValueError("Acceleration cannot be zero")
            return Time.from_seconds(self.to_ms / other.to_ms2)
        elif isinstance(other, Speed):
            if other.to_ms == 0:
                raise ValueError("Speed cannot be zero")
            return self.to_ms / other.to_ms
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Speed.from_ms(self.to_ms / other)

        return NotImplemented

    def __mul__(self, other):
        if isinstance(other, Time):
            return Distance.from_meters(self.to_ms * other.to_seconds)
        elif isinstance(other, (int, float)):
            return Speed.from_ms(self.to_ms * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        elif isinstance(other, Time):
            return self.__mul__(other)
        return NotImplemented

    def __repr__(self):
        return f"{self._ms} m/s"


@total_ordering
class Temperature:
    _F_OFFSET = 32.0
    _F_FACTOR = 1.8
    _K_OFFSET = 273.15
    ABS_ZERO_C = -273.15

    def __init__(self, celsius: float):
        if math.isnan(celsius) or celsius < self.ABS_ZERO_C or math.isinf(celsius):
            raise ValueError(f"Below absolute zero or invalid value: {celsius}")
        self._celsius = celsius

    @classmethod
    def from_celsius(cls, v: float): return cls(v)
    
    @classmethod
    def from_fahrenheit(cls, v: float): 
        return cls((v - cls._F_OFFSET) / cls._F_FACTOR)

    @classmethod
    def from_kelvin(cls, v: float): 
        return cls(v - cls._K_OFFSET)

    @property
    def to_celsius(self): return self._celsius

    @property
    def to_fahrenheit(self): return self._celsius * self._F_FACTOR + self._F_OFFSET

    @property
    def to_kelvin(self): return self._celsius + self._K_OFFSET

    def compare_to(self, other: 'Temperature') -> int:
        if not isinstance(other, Temperature):
            raise TypeError("Comparison requires a Temperature instance")
        if self._celsius < other._celsius:
            return -1
        elif self._celsius > other._celsius:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Temperature):
            return NotImplemented
        return self._celsius == other._celsius

    def __lt__(self, other):
        if not isinstance(other, Temperature):
            return NotImplemented
        return self._celsius < other._celsius

    def __add__(self, other):
        if not isinstance(other, Temperature):
            return NotImplemented
        return Temperature.from_celsius(
            self.to_celsius + other.to_celsius
        )

    def __sub__(self, other):
        if not isinstance(other, Temperature):
            return NotImplemented
        return Temperature.from_celsius(
            self.to_celsius - other.to_celsius
        )

    def __repr__(self):
        return f"{self._celsius} °C"


@total_ordering
class Mass:
    _G_TO_KG = 0.001
    _LB_TO_KG = 0.45359237
    _OZ_TO_KG = 0.028349523125

    def __init__(self, kg: float):
        if math.isnan(kg) or kg < 0 or math.isinf(kg):
            raise ValueError("Mass must be a non-negative finite number")
        self._kg = kg

    @classmethod
    def from_kg(cls, v: float):
        return cls(v)

    @classmethod
    def from_gram(cls, v: float):
        return cls(v * cls._G_TO_KG)

    @classmethod
    def from_lb(cls, v: float):
        return cls(v * cls._LB_TO_KG)

    @classmethod
    def from_oz(cls, v: float):
        return cls(v * cls._OZ_TO_KG)

    @property
    def to_kg(self):
        return self._kg

    @property
    def to_gram(self):
        return self._kg / self._G_TO_KG

    @property
    def to_lb(self):
        return self._kg / self._LB_TO_KG

    @property
    def to_oz(self):
        return self._kg / self._OZ_TO_KG

    def compare_to(self, other: 'Mass') -> int:
        if not isinstance(other, Mass):
            raise TypeError("Comparison requires a Mass instance")
        if self._kg < other._kg:
            return -1
        elif self._kg > other._kg:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Mass):
            return NotImplemented
        return self._kg == other._kg

    def __lt__(self, other):
        if not isinstance(other, Mass):
            return NotImplemented
        return self._kg < other._kg

    def __add__(self, other: 'Mass') -> 'Mass':
        if not isinstance(other, Mass):
            return NotImplemented
        return Mass.from_kg(self.to_kg + other.to_kg)

    def __sub__(self, other: 'Mass') -> 'Mass':
        if not isinstance(other, Mass):
            return NotImplemented
        return Mass.from_kg(self.to_kg - other.to_kg)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Mass.from_kg(self.to_kg * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Mass.from_kg(self.to_kg / other)
        elif isinstance(other, Mass):
            if other.to_kg == 0:
                raise ValueError("Mass cannot be zero")
            return self.to_kg / other.to_kg
        return NotImplemented

    def __repr__(self):
        return f"{self._kg} kg"


@total_ordering
class Distance:
    _kmToM = 1000.0
    _mileToM = 1609.344
    _ftToM = 0.3048
    _inToM = 0.0254
    _MM_TO_M = 0.001

    def __init__(self, meter: float):
        if math.isnan(meter) or meter < 0 or math.isinf(meter):
            raise ValueError("Invalid distance")
        self._meters = meter

    @classmethod
    def from_meters(cls, v: float):
        return cls(v)

    @classmethod
    def from_km(cls, v: float):
        return cls(v * cls._kmToM)

    @classmethod
    def from_mile(cls, v: float):
        return cls(v * cls._mileToM)

    @classmethod
    def from_feet(cls, v: float):
        return cls(v * cls._ftToM)

    @classmethod
    def from_inch(cls, v: float):
        return cls(v * cls._inToM)

    @classmethod
    def from_mm(cls, v):
        return cls(v * cls._MM_TO_M)

    @property
    def to_meters(self):
        return self._meters

    @property
    def to_km(self):
        return self._meters / self._kmToM

    @property
    def to_mile(self):
        return self._meters / self._mileToM

    @property
    def to_feet(self):
        return self._meters / self._ftToM

    @property
    def to_inch(self):
        return self._meters / self._inToM

    @property
    def to_mm(self):
        return self._meters / self._MM_TO_M

    def compare_to(self, other: 'Distance') -> int:
        if not isinstance(other, Distance):
            raise TypeError("Comparison requires a Distance instance")
        if self._meters < other._meters:
            return -1
        elif self._meters > other._meters:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Distance):
            return NotImplemented
        return self._meters == other._meters

    def __lt__(self, other):
        if not isinstance(other, Distance):
            return NotImplemented
        return self._meters < other._meters

    def __add__(self, other: 'Distance') -> 'Distance':
        if not isinstance(other, Distance):
            return NotImplemented
        return Distance.from_meters(self.to_meters + other.to_meters)

    def __sub__(self, other: 'Distance') -> 'Distance':
        if not isinstance(other, Distance):
            return NotImplemented
        return Distance.from_meters(self.to_meters - other.to_meters)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Distance.from_meters(self.to_meters * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Time):
            if other.to_seconds == 0:
                raise ValueError("Time cannot be zero")
            return Speed.from_ms(self.to_meters / other.to_seconds)
        elif isinstance(other, Speed):
            if other.to_ms == 0:
                raise ValueError("Speed cannot be zero")
            return Time.from_seconds(self.to_meters / other.to_ms)
        elif isinstance(other, Distance):
            if other.to_meters == 0:
                raise ValueError("Distance cannot be zero")
            return self.to_meters / other.to_meters
        elif isinstance(other, EvEfficiency):
            return Energy.from_joules(self.to_km / other.to_km_per_kwh * 3600000.0)
        elif isinstance(other, Energy):
            if other.to_joules == 0:
                raise ValueError("Energy cannot be zero")
            return EvEfficiency.from_km_per_kwh(self.to_km / other.to_kwh)
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Distance.from_meters(self.to_meters / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._meters} m"


@total_ordering
class Pressure:
    _BAR_TO_KPA = 100.0
    _PSI_TO_KPA = 6.894757293168361

    def __init__(self, kpa: float):
        if math.isnan(kpa) or kpa < 0 or math.isinf(kpa):
            raise ValueError("Pressure must be a non-negative finite number")
        self._kpa = kpa

    @classmethod
    def from_kpa(cls, v: float):
        return cls(v)

    @classmethod
    def from_bar(cls, v: float):
        return cls(v * cls._BAR_TO_KPA)

    @classmethod
    def from_psi(cls, v: float):
        return cls(v * cls._PSI_TO_KPA)

    @property
    def to_kpa(self):
        return self._kpa

    @property
    def to_bar(self):
        return self._kpa / self._BAR_TO_KPA

    @property
    def to_psi(self):
        return self._kpa / self._PSI_TO_KPA

    def compare_to(self, other: 'Pressure') -> int:
        if not isinstance(other, Pressure):
            raise TypeError("Comparison requires a Pressure instance")
        if self._kpa < other._kpa:
            return -1
        elif self._kpa > other._kpa:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Pressure):
            return NotImplemented
        return self._kpa == other._kpa

    def __lt__(self, other):
        if not isinstance(other, Pressure):
            return NotImplemented
        return self._kpa < other._kpa

    def __repr__(self):
        return f"{self._kpa} kPa"

    def __add__(self, other: 'Pressure') -> 'Pressure':
        if not isinstance(other, Pressure):
            return NotImplemented
        return Pressure.from_kpa(self.to_kpa + other.to_kpa)

    def __sub__(self, other: 'Pressure') -> 'Pressure':
        if not isinstance(other, Pressure):
            return NotImplemented
        return Pressure.from_kpa(self.to_kpa - other.to_kpa)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Pressure.from_kpa(self.to_kpa * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Pressure):
            if other.to_kpa == 0:
                raise ValueError("Pressure cannot be zero")
            return self.to_kpa / other.to_kpa
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Pressure.from_kpa(self.to_kpa / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._kpa} kPa"


@total_ordering
class Power:
    _PS_TO_KW = 0.73549875
    _HP_TO_KW = 0.7456998715822702

    def __init__(self, kw: float):
        if math.isnan(kw) or kw < 0 or math.isinf(kw):
            raise ValueError(f"Power must be a non-negative finite number: {kw}")
        self._kw = kw

    @classmethod
    def from_kw(cls, v):
        return cls(v)

    @classmethod
    def from_ps(cls, v):
        return cls(v * cls._PS_TO_KW)

    @classmethod
    def from_hp(cls, v):
        return cls(v * cls._HP_TO_KW)

    @property
    def to_kw(self):
        return self._kw

    @property
    def to_ps(self):
        return self._kw / self._PS_TO_KW

    @property
    def to_hp(self):
        return self._kw / self._HP_TO_KW

    def compare_to(self, other: 'Power') -> int:
        if not isinstance(other, Power):
            raise TypeError("Comparison requires a Power instance")
        if self._kw < other._kw:
            return -1
        elif self._kw > other._kw:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Power):
            return NotImplemented
        return self._kw == other._kw

    def __lt__(self, other):
        if not isinstance(other, Power):
            return NotImplemented
        return self._kw < other._kw

    def __repr__(self):
        return f"{self._kw} kW"

    def __add__(self, other: 'Power') -> 'Power':
        if not isinstance(other, Power):
            return NotImplemented
        return Power.from_kw(self.to_kw + other.to_kw)

    def __sub__(self, other: 'Power') -> 'Power':
        if not isinstance(other, Power):
            return NotImplemented
        return Power.from_kw(self.to_kw - other.to_kw)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Power.from_kw(self.to_kw * other)
        elif isinstance(other, Time):
            return Energy.from_joules(self.to_kw * 1000.0 * other.to_seconds)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Power):
            if other.to_kw == 0:
                raise ValueError("Power cannot be zero")
            return self.to_kw / other.to_kw
        elif isinstance(other, Voltage):
            if other.to_volts == 0:
                raise ValueError("Voltage cannot be zero")
            return Current.from_amps(self.to_kw * 1000.0 / other.to_volts)
        elif isinstance(other, Current):
            if other.to_amps == 0:
                raise ValueError("Current cannot be zero")
            return Voltage.from_volts(self.to_kw * 1000.0 / other.to_amps)
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Power.from_kw(self.to_kw / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._kw} kW"

@total_ordering
class Torque:
    _KGFM_TO_NM = 9.80665
    _LBFT_TO_NM = 1.3558179483314003

    def __init__(self, nm: float):
        if math.isnan(nm) or nm < 0 or math.isinf(nm): 
            raise ValueError("Torque must be a non-negative finite number")
        self._nm = nm

    @classmethod
    def from_nm(cls, v: float):
        return cls(v)

    @classmethod
    def from_kgfm(cls, v: float):
        return cls(v * cls._KGFM_TO_NM)

    @classmethod
    def from_lbft(cls, v: float):
        return cls(v * cls._LBFT_TO_NM)

    @property
    def to_nm(self):
        return self._nm

    @property
    def to_kgfm(self):
        return self._nm / self._KGFM_TO_NM

    @property
    def to_lbft(self):
        return self._nm / self._LBFT_TO_NM

    def compare_to(self, other: 'Torque') -> int:
        if not isinstance(other, Torque):
            raise TypeError("Comparison requires a Torque instance")
        if self._nm < other._nm:
            return -1
        elif self._nm > other._nm:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Torque):
            return NotImplemented
        return self._nm == other._nm

    def __lt__(self, other):
        if not isinstance(other, Torque):
            return NotImplemented
        return self._nm < other._nm

    def __add__(self, other: 'Torque') -> 'Torque':
        if not isinstance(other, Torque):
            return NotImplemented
        return Torque.from_nm(self.to_nm + other.to_nm)

    def __sub__(self, other: 'Torque') -> 'Torque':
        if not isinstance(other, Torque):
            return NotImplemented
        return Torque.from_nm(self.to_nm - other.to_nm)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Torque.from_nm(self.to_nm * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Torque):
            if other.to_nm == 0:
                raise ValueError("Torque cannot be zero")
            return self.to_nm / other.to_nm
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Torque.from_nm(self.to_nm / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._nm} Nm"


@total_ordering
class Angle:
    _DEG_TO_RAD = math.pi / 180.0

    def __init__(self, rad: float):
        if math.isnan(rad) or math.isinf(rad):
            raise ValueError("Invalid Angle")
        self._rad = rad

    @classmethod
    def from_radians(cls, v: float):
        return cls(v)

    @classmethod
    def from_degrees(cls, v: float):
        return cls(v * cls._DEG_TO_RAD)

    @property
    def to_radians(self):
        return self._rad

    @property
    def to_degrees(self):
        return self._rad / self._DEG_TO_RAD

    def normalize_radians(self) -> 'Angle':
        two_pi = 2.0 * math.pi
        r = math.fmod(self._rad, two_pi)
        if r < 0.0:
            r += two_pi
        return Angle.from_radians(r)

    def normalize_degrees(self) -> 'Angle':
        r = math.fmod(self.to_degrees, 360.0)
        if r < 0.0:
            r += 360.0
        return Angle.from_degrees(r)

    def normalized(self) -> 'Angle':
        two_pi = 2.0 * math.pi
        r = self._rad % two_pi
        if r < 0.0:
            r += two_pi
        return Angle.from_radians(r)

    def normalize_signed_radians(self) -> 'Angle':
        two_pi = 2.0 * math.pi
        r = math.fmod(self._rad + math.pi, two_pi)
        if r < 0.0:
            r += two_pi
        return Angle.from_radians(r - math.pi)

    def normalize_signed_degrees(self) -> 'Angle':
        r = math.fmod(self.to_degrees + 180.0, 360.0)
        if r < 0.0:
            r += 360.0
        return Angle.from_degrees(r - 180.0)

    def normalized_signed(self) -> 'Angle':
        two_pi = 2.0 * math.pi
        r = (self._rad + math.pi) % two_pi
        if r < 0.0:
            r += two_pi
        r -= math.pi
        return Angle.from_radians(r)

    def compare_to(self, other: 'Angle') -> int:
        if not isinstance(other, Angle):
            raise TypeError("Comparison requires an Angle instance")
        if self._rad < other._rad:
            return -1
        elif self._rad > other._rad:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Angle):
            return NotImplemented
        return self._rad == other._rad

    def __lt__(self, other):
        if not isinstance(other, Angle):
            return NotImplemented
        return self._rad < other._rad

    def __add__(self, other: 'Angle') -> 'Angle':
        if not isinstance(other, Angle):
            return NotImplemented
        return Angle.from_radians(self.to_radians + other.to_radians)

    def __sub__(self, other: 'Angle') -> 'Angle':
        if not isinstance(other, Angle):
            return NotImplemented
        return Angle.from_radians(self.to_radians - other.to_radians)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Angle.from_radians(self.to_radians * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Angle):
            if other.to_radians == 0:
                raise ValueError("Angle cannot be zero")
            return self.to_radians / other.to_radians
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Angle.from_radians(self.to_radians / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._rad} rad"


@total_ordering
class Efficiency:
    _MPG_TO_KML = 0.425143707430272
    _MPG_IMP_TO_KML = 0.3540061899346471

    def __init__(self, v: float):
        if v <= 0 or math.isnan(v) or math.isinf(v):
            raise ValueError("Must be positive")
        self._kml = v

    @classmethod
    def from_kml(cls, v: float):
        return cls(v)

    @classmethod
    def from_l100km(cls, v: float):
        if v == 0:
            raise ValueError("Must be positive")
        return cls(100.0 / v)

    @classmethod
    def from_mpg(cls, v: float):
        return cls(v * cls._MPG_TO_KML)

    @classmethod
    def from_mpg_us(cls, v: float):
        return cls.from_mpg(v)

    @classmethod
    def from_mpg_imp(cls, v: float):
        return cls(v * cls._MPG_IMP_TO_KML)

    @property
    def to_kml(self):
        return self._kml

    @property
    def to_l100km(self):
        return 100.0 / self._kml

    @property
    def to_mpg(self):
        return self._kml / self._MPG_TO_KML

    @property
    def to_mpg_us(self):
        return self.to_mpg

    @property
    def to_mpg_imp(self):
        return self._kml / self._MPG_IMP_TO_KML

    def compare_to(self, other: 'Efficiency') -> int:
        if not isinstance(other, Efficiency):
            raise TypeError("Comparison requires an Efficiency instance")
        if self._kml < other._kml:
            return -1
        elif self._kml > other._kml:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Efficiency):
            return NotImplemented
        return self._kml == other._kml

    def __lt__(self, other):
        if not isinstance(other, Efficiency):
            return NotImplemented
        return self._kml < other._kml

    def __add__(self, other: 'Efficiency') -> 'Efficiency':
        if not isinstance(other, Efficiency):
            return NotImplemented
        return Efficiency.from_kml(self.to_kml + other.to_kml)

    def __sub__(self, other: 'Efficiency') -> 'Efficiency':
        if not isinstance(other, Efficiency):
            return NotImplemented
        return Efficiency.from_kml(self.to_kml - other.to_kml)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Efficiency.from_kml(self.to_kml * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Efficiency):
            if other.to_kml == 0:
                raise ValueError("Efficiency cannot be zero")
            return self.to_kml / other.to_kml
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Efficiency.from_kml(self.to_kml / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._kml} km/L"


@total_ordering
class EvEfficiency:
    _MILE_TO_KM = 1.609344

    def __init__(self, v: float):
        if v <= 0 or math.isnan(v) or math.isinf(v):
            raise ValueError("Must be positive")
        self._v = v

    @classmethod
    def from_km_per_kwh(cls, v):
        return cls(v)

    @classmethod
    def from_wh_per_km(cls, v):
        if v == 0:
            raise ValueError("Must be positive")
        return cls(1000.0 / v)

    @classmethod
    def from_kwh_per_100km(cls, v):
        if v == 0:
            raise ValueError("Must be positive")
        return cls(100.0 / v)

    @classmethod
    def from_miles_per_kwh(cls, v):
        return cls(v * cls._MILE_TO_KM)

    @property
    def to_km_per_kwh(self):
        return self._v

    @property
    def to_wh_per_km(self):
        return 1000.0 / self._v

    @property
    def to_kwh_per_100km(self):
        return 100.0 / self._v

    @property
    def to_miles_per_kwh(self):
        return self._v / self._MILE_TO_KM

    def compare_to(self, other: 'EvEfficiency') -> int:
        if not isinstance(other, EvEfficiency):
            raise TypeError("Comparison requires an EvEfficiency instance")
        if self._v < other._v:
            return -1
        elif self._v > other._v:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, EvEfficiency):
            return NotImplemented
        return self._v == other._v

    def __lt__(self, other):
        if not isinstance(other, EvEfficiency):
            return NotImplemented
        return self._v < other._v

    def __add__(self, other: 'EvEfficiency') -> 'EvEfficiency':
        if not isinstance(other, EvEfficiency):
            return NotImplemented
        return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh + other.to_km_per_kwh)

    def __sub__(self, other: 'EvEfficiency') -> 'EvEfficiency':
        if not isinstance(other, EvEfficiency):
            return NotImplemented
        return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh - other.to_km_per_kwh)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, EvEfficiency):
            if other.to_km_per_kwh == 0:
                raise ValueError("EvEfficiency cannot be zero")
            return self.to_km_per_kwh / other.to_km_per_kwh
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._v} km/kWh"


@total_ordering
class Energy:
    _WH_TO_JOULES = 3600.0
    _KWH_TO_JOULES = 3600000.0

    def __init__(self, joules: float):
        if math.isnan(joules) or joules < 0 or math.isinf(joules):
            raise ValueError(f"Energy must be a non-negative finite number: {joules}")
        self._joules = joules

    @classmethod
    def from_joules(cls, v):
        return cls(v)

    @classmethod
    def from_wh(cls, v):
        return cls(v * cls._WH_TO_JOULES)

    @classmethod
    def from_kwh(cls, v):
        return cls(v * cls._KWH_TO_JOULES)

    @property
    def to_joules(self):
        return self._joules

    @property
    def to_wh(self):
        return self._joules / self._WH_TO_JOULES

    @property
    def to_kwh(self):
        return self._joules / self._KWH_TO_JOULES

    def compare_to(self, other: 'Energy') -> int:
        if not isinstance(other, Energy):
            raise TypeError("Comparison requires a Energy instance")
        if self._joules < other._joules:
            return -1
        elif self._joules > other._joules:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Energy):
            return NotImplemented
        return self._joules == other._joules

    def __lt__(self, other):
        if not isinstance(other, Energy):
            return NotImplemented
        return self._joules < other._joules

    def __add__(self, other: 'Energy') -> 'Energy':
        if not isinstance(other, Energy):
            return NotImplemented
        return Energy.from_joules(self.to_joules + other.to_joules)

    def __sub__(self, other: 'Energy') -> 'Energy':
        if not isinstance(other, Energy):
            return NotImplemented
        return Energy.from_joules(self.to_joules - other.to_joules)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Energy.from_joules(self.to_joules * other)
        elif isinstance(other, EvEfficiency):
            return Distance.from_meters(self.to_kwh * other.to_km_per_kwh * 1000.0)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        elif isinstance(other, EvEfficiency):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Power):
            if other.to_kw == 0:
                raise ValueError("Power cannot be zero")
            return Time.from_seconds(self.to_joules / (other.to_kw * 1000.0))
        elif isinstance(other, Time):
            if other.to_seconds == 0:
                raise ValueError("Time cannot be zero")
            return Power.from_kw(self.to_joules / other.to_seconds / 1000.0)
        elif isinstance(other, Energy):
            if other.to_joules == 0:
                raise ValueError("Energy cannot be zero")
            return self.to_joules / other.to_joules
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Energy.from_joules(self.to_joules / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._joules} J"


@total_ordering
class Voltage:
    _MV_TO_VOLTS = 0.001
    _KV_TO_VOLTS = 1000.0

    def __init__(self, volts: float):
        if math.isnan(volts) or volts < 0 or math.isinf(volts):
            raise ValueError(f"Voltage must be a non-negative finite number: {volts}")
        self._volts = volts

    @classmethod
    def from_volts(cls, v):
        return cls(v)

    @classmethod
    def from_millivolts(cls, v):
        return cls(v * cls._MV_TO_VOLTS)

    @classmethod
    def from_kilovolts(cls, v):
        return cls(v * cls._KV_TO_VOLTS)

    @property
    def to_volts(self):
        return self._volts

    @property
    def to_millivolts(self):
        return self._volts / self._MV_TO_VOLTS

    @property
    def to_kilovolts(self):
        return self._volts / self._KV_TO_VOLTS

    def compare_to(self, other: 'Voltage') -> int:
        if not isinstance(other, Voltage):
            raise TypeError("Comparison requires a Voltage instance")
        if self._volts < other._volts:
            return -1
        elif self._volts > other._volts:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Voltage):
            return NotImplemented
        return self._volts == other._volts

    def __lt__(self, other):
        if not isinstance(other, Voltage):
            return NotImplemented
        return self._volts < other._volts

    def __add__(self, other: 'Voltage') -> 'Voltage':
        if not isinstance(other, Voltage):
            return NotImplemented
        return Voltage.from_volts(self.to_volts + other.to_volts)

    def __sub__(self, other: 'Voltage') -> 'Voltage':
        if not isinstance(other, Voltage):
            return NotImplemented
        return Voltage.from_volts(self.to_volts - other.to_volts)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Voltage.from_volts(self.to_volts * other)
        elif isinstance(other, Current):
            return Power.from_kw(self.to_volts * other.to_amps / 1000.0)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        elif isinstance(other, Current):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Voltage):
            if other.to_volts == 0:
                raise ValueError("Voltage cannot be zero")
            return self.to_volts / other.to_volts
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Voltage.from_volts(self.to_volts / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._volts} V"


@total_ordering
class Current:
    _MA_TO_AMPS = 0.001

    def __init__(self, amps: float):
        if math.isnan(amps) or math.isinf(amps):
            raise ValueError(f"Current must be a finite number: {amps}")
        self._amps = amps

    @classmethod
    def from_amps(cls, v):
        return cls(v)

    @classmethod
    def from_milliamps(cls, v):
        return cls(v * cls._MA_TO_AMPS)

    @property
    def to_amps(self):
        return self._amps

    @property
    def to_milliamps(self):
        return self._amps / self._MA_TO_AMPS

    def compare_to(self, other: 'Current') -> int:
        if not isinstance(other, Current):
            raise TypeError("Comparison requires a Current instance")
        if self._amps < other._amps:
            return -1
        elif self._amps > other._amps:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Current):
            return NotImplemented
        return self._amps == other._amps

    def __lt__(self, other):
        if not isinstance(other, Current):
            return NotImplemented
        return self._amps < other._amps

    def __add__(self, other: 'Current') -> 'Current':
        if not isinstance(other, Current):
            return NotImplemented
        return Current.from_amps(self.to_amps + other.to_amps)

    def __sub__(self, other: 'Current') -> 'Current':
        if not isinstance(other, Current):
            return NotImplemented
        return Current.from_amps(self.to_amps - other.to_amps)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Current.from_amps(self.to_amps * other)
        elif isinstance(other, Voltage):
            return Power.from_kw(other.to_volts * self.to_amps / 1000.0)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        elif isinstance(other, Voltage):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Current):
            if other.to_amps == 0:
                raise ValueError("Current cannot be zero")
            return self.to_amps / other.to_amps
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Current.from_amps(self.to_amps / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._amps} A"


@total_ordering
class Volume:
    _US_GAL = 3.785411784
    _IMP_GAL = 4.54609

    def __init__(self, liters: float):
        if math.isnan(liters) or liters < 0 or math.isinf(liters):
            raise ValueError("Volume must be a non-negative finite number")
        self._l = liters

    @classmethod
    def from_liters(cls, v):
        return cls(v)

    @classmethod
    def from_ml(cls, v):
        return cls(v / 1000.0)

    @classmethod
    def from_us_gallons(cls, v):
        return cls(v * cls._US_GAL)

    @classmethod
    def from_imp_gallons(cls, v):
        return cls(v * cls._IMP_GAL)

    @property
    def to_liters(self):
        return self._l

    @property
    def to_ml(self):
        return self._l * 1000.0

    @property
    def to_us_gallons(self):
        return self._l / self._US_GAL

    @property
    def to_imp_gallons(self):
        return self._l / self._IMP_GAL

    def compare_to(self, other: 'Volume') -> int:
        if not isinstance(other, Volume):
            raise TypeError("Comparison requires a Volume instance")
        if self._l < other._l:
            return -1
        elif self._l > other._l:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Volume):
            return NotImplemented
        return self._l == other._l

    def __lt__(self, other):
        if not isinstance(other, Volume):
            return NotImplemented
        return self._l < other._l

    def __add__(self, other: 'Volume') -> 'Volume':
        if not isinstance(other, Volume):
            return NotImplemented
        return Volume.from_liters(self.to_liters + other.to_liters)

    def __sub__(self, other: 'Volume') -> 'Volume':
        if not isinstance(other, Volume):
            return NotImplemented
        return Volume.from_liters(self.to_liters - other.to_liters)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Volume.from_liters(self.to_liters * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, Volume):
            if other.to_liters == 0:
                raise ValueError("Volume cannot be zero")
            return self.to_liters / other.to_liters
        elif isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Volume.from_liters(self.to_liters / other)
        return NotImplemented

    def __repr__(self):
        return f"{self._l} L"


@total_ordering
class Time:
    def __init__(self, s: float):
        if math.isnan(s) or s < 0 or math.isinf(s):
            raise ValueError("Invalid Time")
        self._s = s

    @classmethod
    def from_seconds(cls, v):
        return cls(v)

    @classmethod
    def from_minutes(cls, v):
        return cls(v * 60.0)

    @classmethod
    def from_hours(cls, v):
        return cls(v * 3600.0)

    @property
    def to_seconds(self):
        return self._s

    @property
    def to_minutes(self):
        return self._s / 60.0

    @property
    def to_hours(self):
        return self._s / 3600.0

    def compare_to(self, other: 'Time') -> int:
        if not isinstance(other, Time):
            raise TypeError("Comparison requires a Time instance")
        if self._s < other._s:
            return -1
        elif self._s > other._s:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Time):
            return NotImplemented
        return self._s == other._s

    def __lt__(self, other):
        if not isinstance(other, Time):
            return NotImplemented
        return self._s < other._s

    def __add__(self, other: 'Time') -> 'Time':
        if not isinstance(other, Time):
            return NotImplemented
        return Time.from_seconds(self.to_seconds + other.to_seconds)

    def __sub__(self, other: 'Time') -> 'Time':
        if not isinstance(other, Time):
            return NotImplemented
        return Time.from_seconds(self.to_seconds - other.to_seconds)

    def __mul__(self, other):
        if isinstance(other, (int, float)):
            return Time.from_seconds(self.to_seconds * other)
        elif isinstance(other, Speed):
            return other * self
        elif isinstance(other, Acceleration):
            return Speed.from_ms(self.to_seconds * other.to_ms2)
        elif isinstance(other, Power):
            return Energy.from_joules(other.to_kw * 1000.0 * self.to_seconds)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        elif isinstance(other, Speed):
            return other * self
        elif isinstance(other, Acceleration):
            return Speed.from_ms(self.to_seconds * other.to_ms2)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Time.from_seconds(self.to_seconds / other)
        elif isinstance(other, Time):
            if other.to_seconds == 0:
                raise ValueError("Time cannot be zero")
            return self.to_seconds / other.to_seconds
        return NotImplemented

    def __repr__(self):
        return f"{self._s} s"


@total_ordering
class Acceleration:
    def __init__(self, a: float):
        if math.isnan(a) or math.isinf(a): 
            raise ValueError("Invalid Acceleration")
        self._a = a

    @classmethod
    def from_ms2(cls, a: float):
        return cls(a)

    @classmethod
    def from_speed_and_time(cls, s, t):
        seconds = t.to_seconds
        if seconds == 0:
            raise ValueError("Time cannot be zero for acceleration calculation")
        return cls(s.to_ms / seconds)

    @property
    def to_ms2(self):
        return self._a

    def compare_to(self, other: 'Acceleration') -> int:
        if not isinstance(other, Acceleration):
            raise TypeError("Comparison requires an Acceleration instance")
        if self._a < other._a:
            return -1
        elif self._a > other._a:
            return 1
        return 0

    def __eq__(self, other):
        if not isinstance(other, Acceleration):
            return NotImplemented
        return self._a == other._a

    def __lt__(self, other):
        if not isinstance(other, Acceleration):
            return NotImplemented
        return self._a < other._a

    def __add__(self, other: 'Acceleration') -> 'Acceleration':
        if not isinstance(other, Acceleration):
            return NotImplemented
        return Acceleration.from_ms2(self.to_ms2 + other.to_ms2)

    def __sub__(self, other: 'Acceleration') -> 'Acceleration':
        if not isinstance(other, Acceleration):
            return NotImplemented
        return Acceleration.from_ms2(self.to_ms2 - other.to_ms2)

    def __mul__(self, other):
        if isinstance(other, Time):
            return Speed.from_ms(self.to_ms2 * other.to_seconds)
        elif isinstance(other, (int, float)):
            return Acceleration.from_ms2(self.to_ms2 * other)
        return NotImplemented

    def __rmul__(self, other):
        if isinstance(other, (int, float)):
            return self.__mul__(other)
        elif isinstance(other, Time):
            return Speed.from_ms(self.to_ms2 * other.to_seconds)
        return NotImplemented

    def __truediv__(self, other):
        if isinstance(other, (int, float)):
            if other == 0:
                raise ValueError("Division by zero")
            return Acceleration.from_ms2(self.to_ms2 / other)
        elif isinstance(other, Acceleration):
            if other.to_ms2 == 0:
                raise ValueError("Acceleration cannot be zero")
            return self.to_ms2 / other.to_ms2
        elif isinstance(other, Time):
            if other.to_seconds == 0:
                raise ValueError("Time cannot be zero")
            return Acceleration.from_ms2(self.to_ms2 / other.to_seconds)
        return NotImplemented

    def __repr__(self):
        return f"{self._a} m/s^2"
