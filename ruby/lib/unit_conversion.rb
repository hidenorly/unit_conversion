#!/usr/bin/env ruby
#  Copyright (C) 2026 hidenorly
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#      http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

# Sign policy (identical in all language implementations, not configurable;
# see README "Sign policy"):
#   Non-negative (>= 0): Speed, Mass, Distance, Pressure, Power, Torque, Volume, Time, Energy, Voltage
#   Strictly positive (> 0): Efficiency, EvEfficiency
#   Lower-bounded: Temperature >= -273.15 C (absolute zero)
#   Signed (finite only): Acceleration, Angle, Current

UNIT_CONVERSION_VERSION = "1.0.0"

class ScalarLeftOperand
  def initialize(value)
    @value = value
  end

  def *(other)
    return other * @value
  end

  def +(other)
    raise ArgumentError, "Unsupported operation: Numeric + #{other.class}"
  end

  def -(other)
    raise ArgumentError, "Unsupported operation: Numeric - #{other.class}"
  end

  def /(other)
    raise ArgumentError, "Unsupported operation: Numeric / #{other.class}"
  end
end

module ScalarLeftMultiplication
  def coerce(other)
    case other
    when Numeric
      return [ScalarLeftOperand.new(other), self]
    else
      super
    end
  end
end

class Speed
  include Comparable
  include ScalarLeftMultiplication

  KMH_TO_MS = 3.6
  MPH_TO_MS = 0.44704

  private_class_method :new

  def initialize(ms)
    val = ms.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @ms = val
  end

  def self.from_ms(value)
    return new(value)
  end

  def self.from_kmh(value)
    return new(value / KMH_TO_MS)
  end

  def self.from_mph(value)
    return new(value * MPH_TO_MS)
  end

  def to_kmh
    return @ms * KMH_TO_MS
  end

  def to_mph
    return @ms / MPH_TO_MS
  end

  def to_ms
    return @ms
  end

  def <=>(other)
    return nil unless other.is_a?(Speed)
    return self.to_ms <=> other.to_ms
  end

  def +(other)
    case other
    when Speed
      return Speed.from_ms(self.to_ms + other.to_ms)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Speed
      return Speed.from_ms(self.to_ms - other.to_ms)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Time
      return Distance.from_meters(self.to_ms * other.to_seconds)
    when Numeric
      return Speed.from_ms(self.to_ms * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Speed
      raise ArgumentError, "Division by zero" if other.to_ms == 0
      return self.to_ms / other.to_ms
    when Time
      raise ArgumentError, "Division by zero" if other.to_seconds == 0
      return Acceleration.from_ms2(self.to_ms / other.to_seconds)
    when Acceleration
      raise ArgumentError, "Division by zero" if other.to_ms2 == 0
      return Time.from_seconds(self.to_ms / other.to_ms2)
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Speed.from_ms(self.to_ms / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@ms} m/s"
  end
end


class Temperature
  include Comparable
  include ScalarLeftMultiplication

  F_OFFSET = 32.0
  F_FACTOR = 1.8
  K_OFFSET = 273.15

  ABS_ZERO_C = -273.15

  private_class_method :new

  def initialize(celsius)
    val = celsius.to_f
    raise ArgumentError if val.nan? || val < ABS_ZERO_C || val.infinite?
    @celsius = val
  end

  def self.from_celsius(v)
    return new(v)
  end

  def self.from_fahrenheit(v)
    return new((v - F_OFFSET) / F_FACTOR)
  end

  def self.from_kelvin(v)
    return new(v - K_OFFSET)
  end

  def to_celsius()
    return @celsius
  end

  def to_fahrenheit()
    return @celsius * F_FACTOR + F_OFFSET
  end

  def to_kelvin()
    return @celsius + K_OFFSET
  end

  def <=>(other)
    return nil unless other.is_a?(Temperature)
    return self.to_celsius <=> other.to_celsius
  end

  def +(other)
    case other
    when Temperature
      return Temperature.from_celsius(self.to_celsius + other.to_celsius)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Temperature
      return Temperature.from_celsius(self.to_celsius - other.to_celsius)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Temperature.from_celsius(self.to_celsius * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Temperature
      raise ArgumentError, "Division by zero" if other.to_celsius == 0
      return self.to_celsius / other.to_celsius
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Temperature.from_celsius(self.to_celsius / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@celsius} °C"
  end
end


class Mass
  include Comparable
  include ScalarLeftMultiplication

  G_TO_KG = 0.001
  LB_TO_KG = 0.45359237
  OZ_TO_KG = 0.028349523125

  private_class_method :new

  def initialize(kg)
    val = kg.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @kg = val
  end

  def self.from_kg(v)
    return new(v)
  end

  def self.from_gram(v)
    return new(v * G_TO_KG)
  end

  def self.from_lb(v)
    return new(v * LB_TO_KG)
  end

  def self.from_oz(v)
    return new(v * OZ_TO_KG)
  end

  def to_kg
    return @kg
  end

  def to_gram
    return @kg / G_TO_KG
  end

  def to_lb
    return @kg / LB_TO_KG
  end

  def to_oz
    return @kg / OZ_TO_KG
  end

  def <=>(other)
    return nil unless other.is_a?(Mass)
    return self.to_kg <=> other.to_kg
  end

  def +(other)
    case other
    when Mass
      return Mass.from_kg(self.to_kg + other.to_kg)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Mass
      return Mass.from_kg(self.to_kg - other.to_kg)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Mass.from_kg(self.to_kg * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Mass
      raise ArgumentError, "Division by zero" if other.to_kg == 0
      return self.to_kg / other.to_kg
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Mass.from_kg(self.to_kg / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@kg} kg"
  end
end


class Distance
  include Comparable
  include ScalarLeftMultiplication

  KM_TO_M  = 1000.0
  MILE_TO_M = 1609.344
  FT_TO_M   = 0.3048
  IN_TO_M   = 0.0254
  MM_TO_M = 0.001

  private_class_method :new

  def initialize(meters)
    val = meters.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @meters = val
  end

  def self.from_meters(v)
    return new(v)
  end

  def self.from_km(v)
    return new(v * KM_TO_M)
  end

  def self.from_mile(v)
    return new(v * MILE_TO_M)
  end

  def self.from_feet(v)
    return new(v * FT_TO_M)
  end

  def self.from_inch(v)
    return new(v * IN_TO_M)
  end

  def self.from_mm(v)
    return new(v * MM_TO_M)
  end

  def to_meters
    return @meters
  end

  def to_km
    return @meters / KM_TO_M
  end

  def to_mile
    return @meters / MILE_TO_M
  end

  def to_feet
    return @meters / FT_TO_M
  end

  def to_inch
    return @meters / IN_TO_M
  end

  def to_mm
    return @meters / MM_TO_M
  end

  def <=>(other)
    return nil unless other.is_a?(Distance)
    return self.to_meters <=> other.to_meters
  end

  def +(other)
    case other
    when Distance
      return Distance.from_meters(self.to_meters + other.to_meters)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Distance
      return Distance.from_meters(self.to_meters - other.to_meters)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Distance
      raise ArgumentError, "Division by zero" if other.to_meters == 0
      return self.to_meters / other.to_meters
    when Speed
      raise ArgumentError, "Division by zero" if other.to_ms == 0
      return Time.from_seconds(self.to_meters / other.to_ms)
    when EvEfficiency
      return Energy.from_joules(self.to_km / other.to_km_per_kwh * 3600000.0)
    when Energy
      raise ArgumentError, "Division by zero" if other.to_joules == 0
      return EvEfficiency.from_km_per_kwh(self.to_km / other.to_kwh)
    when Time
      raise ArgumentError, "Division by zero" if other.to_seconds == 0
      return Speed.from_ms(self.to_meters / other.to_seconds)
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Distance.from_meters(self.to_meters / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Distance.from_meters(self.to_meters * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@meters} m"
  end
end


class Pressure
  include Comparable
  include ScalarLeftMultiplication

  BAR_TO_KPA = 100.0
  PSI_TO_KPA = 6.894757293168361

  private_class_method :new

  def initialize(kpa)
    val = kpa.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @kpa = val
  end

  def self.from_kpa(v)
    return new(v)
  end

  def self.from_bar(v)
    return new(v * BAR_TO_KPA)
  end

  def self.from_psi(v)
    return new(v * PSI_TO_KPA)
  end

  def to_kpa
    return @kpa
  end

  def to_bar
    return @kpa / BAR_TO_KPA
  end

  def to_psi
    return @kpa / PSI_TO_KPA
  end

  def <=>(other)
    return nil unless other.is_a?(Pressure)
    return self.to_kpa <=> other.to_kpa
  end

  def +(other)
    case other
    when Pressure
      return Pressure.from_kpa(self.to_kpa + other.to_kpa)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Pressure
      return Pressure.from_kpa(self.to_kpa - other.to_kpa)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Pressure.from_kpa(self.to_kpa * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Pressure
      raise ArgumentError, "Division by zero" if other.to_kpa == 0
      return self.to_kpa / other.to_kpa
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Pressure.from_kpa(self.to_kpa / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@kpa} kPa"
  end
end


class Power
  include Comparable
  include ScalarLeftMultiplication

  PS_TO_KW = 0.73549875
  HP_TO_KW = 0.7456998715822702

  private_class_method :new

  def initialize(kw)
    kw = kw.to_f
    raise ArgumentError if kw.nan? || kw < 0 || kw.infinite?
    @kw = kw
  end

  def self.from_kw(v)
    return new(v)
  end

  def self.from_ps(v)
    return new(v * PS_TO_KW)
  end

  def self.from_hp(v)
    return new(v * HP_TO_KW)
  end

  def to_kw
    return @kw
  end

  def to_ps
    return @kw / PS_TO_KW
  end

  def to_hp
    return @kw / HP_TO_KW
  end

  def <=>(other)
    return nil unless other.is_a?(Power)
    return self.to_kw <=> other.to_kw
  end

  def +(other)
    case other
    when Power
      return Power.from_kw(self.to_kw + other.to_kw)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Power
      return Power.from_kw(self.to_kw - other.to_kw)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Power.from_kw(self.to_kw * other)
    when Time
      return Energy.from_joules(self.to_kw * 1000.0 * other.to_seconds)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Power
      raise ArgumentError, "Division by zero" if other.to_kw == 0
      return self.to_kw / other.to_kw
    when Voltage
      raise ArgumentError, "Division by zero" if other.to_volts == 0
      return Current.from_amps(self.to_kw * 1000.0 / other.to_volts)
    when Current
      raise ArgumentError, "Division by zero" if other.to_amps == 0
      return Voltage.from_volts(self.to_kw * 1000.0 / other.to_amps)
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Power.from_kw(self.to_kw / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@kw} kW"
  end
end


class Torque
  include Comparable
  include ScalarLeftMultiplication

  KGFM_TO_NM = 9.80665
  LBFT_TO_NM = 1.3558179483314003

  private_class_method :new

  def initialize(nm)
    val = nm.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @nm = val
  end

  def self.from_nm(v)
    return new(v)
  end

  def self.from_kgfm(v)
    return new(v * KGFM_TO_NM)
  end

  def self.from_lbft(v)
    return new(v * LBFT_TO_NM)
  end

  def to_nm
    return @nm
  end

  def to_kgfm
    return @nm / KGFM_TO_NM
  end

  def to_lbft
    return @nm / LBFT_TO_NM
  end

  def <=>(other)
    return nil unless other.is_a?(Torque)
    return self.to_nm <=> other.to_nm
  end

  def +(other)
    case other
    when Torque
      return Torque.from_nm(self.to_nm + other.to_nm)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Torque
      return Torque.from_nm(self.to_nm - other.to_nm)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Torque.from_nm(self.to_nm * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Torque
      raise ArgumentError, "Division by zero" if other.to_nm == 0
      return self.to_nm / other.to_nm
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Torque.from_nm(self.to_nm / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@nm} Nm"
  end
end


class Angle
  include Comparable
  include ScalarLeftMultiplication

  DEG_TO_RAD = Math::PI / 180.0

  private_class_method :new

  def initialize(rad)
    val = rad.to_f
    raise ArgumentError if val.nan? || val.infinite?
    @rad = val
  end

  def self.from_radians(v)
    return new(v)
  end

  def self.from_degrees(v)
    return new(v * DEG_TO_RAD)
  end

  def to_radians
    return @rad
  end

  def to_degrees
    return @rad / DEG_TO_RAD
  end

  def normalize_radians
    two_pi = 2.0 * Math::PI
    return Angle.from_radians(@rad % two_pi)
  end

  def normalize_degrees
    return Angle.from_degrees(to_degrees % 360.0)
  end

  def normalize_signed
    two_pi = 2.0 * Math::PI
    r = (@rad + Math::PI) % two_pi
    r += two_pi if r < 0
    return Angle.from_radians(r - Math::PI)
  end

  def <=>(other)
    return nil unless other.is_a?(Angle)
    return self.to_radians <=> other.to_radians
  end

  def +(other)
    case other
    when Angle
      return Angle.from_radians(self.to_radians + other.to_radians)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Angle
      return Angle.from_radians(self.to_radians - other.to_radians)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Angle.from_radians(self.to_radians * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Angle
      raise ArgumentError, "Division by zero" if other.to_radians == 0
      return self.to_radians / other.to_radians
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Angle.from_radians(self.to_radians / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@rad} rad"
  end
end


class Efficiency
  include Comparable
  include ScalarLeftMultiplication

  MPG_TO_KML = 0.425143707430272
  MPG_IMP_TO_KML = 0.3540061899346471

  private_class_method :new

  def initialize(v)
    val = v.to_f
    raise ArgumentError, "Must be positive" if val <= 0 || val.nan? || val.infinite?
    @kml = val
  end

  def self.from_kml(v)
    return new(v)
  end

  def self.from_l100km(v)
    raise ArgumentError, "Must be positive" if v == 0
    return new(100.0 / v)
  end

  def self.from_mpg(v)
    return new(v * MPG_TO_KML)
  end

  def self.from_mpg_us(v)
    return from_mpg(v)
  end

  def self.from_mpg_imp(v)
    return new(v * MPG_IMP_TO_KML)
  end

  def to_kml
    return @kml
  end

  def to_l100km
    return 100.0 / @kml
  end

  def to_mpg
    return @kml / MPG_TO_KML
  end

  def to_mpg_us
    return to_mpg
  end

  def to_mpg_imp
    return @kml / MPG_IMP_TO_KML
  end

  def <=>(other)
    return nil unless other.is_a?(Efficiency)
    return self.to_kml <=> other.to_kml
  end

  def +(other)
    case other
    when Efficiency
      return Efficiency.from_kml(self.to_kml + other.to_kml)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Efficiency
      return Efficiency.from_kml(self.to_kml - other.to_kml)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Efficiency.from_kml(self.to_kml * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Efficiency
      raise ArgumentError, "Division by zero" if other.to_kml == 0
      return self.to_kml / other.to_kml
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Efficiency.from_kml(self.to_kml / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@kml} km/L"
  end
end


class EvEfficiency
  include Comparable
  include ScalarLeftMultiplication

  MILE_TO_KM = 1.609344

  private_class_method :new

  def initialize(v)
    val = v.to_f
    raise ArgumentError, "Must be positive" if val <= 0 || val.nan? || val.infinite?
    @v = val
  end

  def self.from_km_per_kwh(v)
    return new(v)
  end

  def self.from_wh_per_km(v)
    raise ArgumentError, "Must be positive" if v == 0
    return new(1000.0 / v)
  end

  def self.from_kwh_per_100km(v)
    raise ArgumentError, "Must be positive" if v == 0
    return new(100.0 / v)
  end

  def self.from_miles_per_kwh(v)
    return new(v * MILE_TO_KM)
  end

  def to_km_per_kwh
    return @v
  end

  def to_wh_per_km
    return 1000.0 / @v
  end

  def to_kwh_per_100km
    return 100.0 / @v
  end

  def to_miles_per_kwh
    return @v / MILE_TO_KM
  end

  def <=>(other)
    return nil unless other.is_a?(EvEfficiency)
    return self.to_km_per_kwh <=> other.to_km_per_kwh
  end

  def +(other)
    case other
    when EvEfficiency
      return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh + other.to_km_per_kwh)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when EvEfficiency
      return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh - other.to_km_per_kwh)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh * other)
    when Energy
      return Distance.from_meters(other.to_kwh * self.to_km_per_kwh * 1000.0)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when EvEfficiency
      raise ArgumentError, "Division by zero" if other.to_km_per_kwh == 0
      return self.to_km_per_kwh / other.to_km_per_kwh
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return EvEfficiency.from_km_per_kwh(self.to_km_per_kwh / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@v} km/kWh"
  end
end

class Energy
  include Comparable
  include ScalarLeftMultiplication

  WH_TO_JOULES = 3600.0
  KWH_TO_JOULES = 3600000.0

  private_class_method :new

  def initialize(joules)
    joules = joules.to_f
    raise ArgumentError if joules.nan? || joules < 0 || joules.infinite?
    @joules = joules
  end

  def self.from_joules(v)
    return new(v)
  end

  def self.from_wh(v)
    return new(v * WH_TO_JOULES)
  end

  def self.from_kwh(v)
    return new(v * KWH_TO_JOULES)
  end

  def to_joules
    return @joules
  end

  def to_wh
    return @joules / WH_TO_JOULES
  end

  def to_kwh
    return @joules / KWH_TO_JOULES
  end

  def <=>(other)
    return nil unless other.is_a?(Energy)
    return self.to_joules <=> other.to_joules
  end

  def +(other)
    case other
    when Energy
      return Energy.from_joules(self.to_joules + other.to_joules)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Energy
      return Energy.from_joules(self.to_joules - other.to_joules)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Energy.from_joules(self.to_joules * other)
    when EvEfficiency
      return Distance.from_meters(self.to_kwh * other.to_km_per_kwh * 1000.0)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Power
      raise ArgumentError, "Division by zero" if other.to_kw == 0
      return Time.from_seconds(self.to_joules / (other.to_kw * 1000.0))
    when Time
      raise ArgumentError, "Division by zero" if other.to_seconds == 0
      return Power.from_kw(self.to_joules / other.to_seconds / 1000.0)
    when Energy
      raise ArgumentError, "Division by zero" if other.to_joules == 0
      return self.to_joules / other.to_joules
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Energy.from_joules(self.to_joules / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@joules} J"
  end
end


class Voltage
  include Comparable
  include ScalarLeftMultiplication

  MV_TO_VOLTS = 0.001
  KV_TO_VOLTS = 1000.0

  private_class_method :new

  def initialize(volts)
    volts = volts.to_f
    raise ArgumentError if volts.nan? || volts < 0 || volts.infinite?
    @volts = volts
  end

  def self.from_volts(v)
    return new(v)
  end

  def self.from_millivolts(v)
    return new(v * MV_TO_VOLTS)
  end

  def self.from_kilovolts(v)
    return new(v * KV_TO_VOLTS)
  end

  def to_volts
    return @volts
  end

  def to_millivolts
    return @volts / MV_TO_VOLTS
  end

  def to_kilovolts
    return @volts / KV_TO_VOLTS
  end

  def <=>(other)
    return nil unless other.is_a?(Voltage)
    return self.to_volts <=> other.to_volts
  end

  def +(other)
    case other
    when Voltage
      return Voltage.from_volts(self.to_volts + other.to_volts)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Voltage
      return Voltage.from_volts(self.to_volts - other.to_volts)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Voltage.from_volts(self.to_volts * other)
    when Current
      return Power.from_kw(self.to_volts * other.to_amps / 1000.0)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Voltage
      raise ArgumentError, "Division by zero" if other.to_volts == 0
      return self.to_volts / other.to_volts
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Voltage.from_volts(self.to_volts / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@volts} V"
  end
end



class Current
  include Comparable
  include ScalarLeftMultiplication

  MA_TO_AMPS = 0.001

  private_class_method :new

  def initialize(amps)
    amps = amps.to_f
    raise ArgumentError if amps.nan? || amps.infinite?
    @amps = amps
  end

  def self.from_amps(v)
    return new(v)
  end

  def self.from_milliamps(v)
    return new(v * MA_TO_AMPS)
  end

  def to_amps
    return @amps
  end

  def to_milliamps
    return @amps / MA_TO_AMPS
  end

  def <=>(other)
    return nil unless other.is_a?(Current)
    return self.to_amps <=> other.to_amps
  end

  def +(other)
    case other
    when Current
      return Current.from_amps(self.to_amps + other.to_amps)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Current
      return Current.from_amps(self.to_amps - other.to_amps)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Current.from_amps(self.to_amps * other)
    when Voltage
      return Power.from_kw(other.to_volts * self.to_amps / 1000.0)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Current
      raise ArgumentError, "Division by zero" if other.to_amps == 0
      return self.to_amps / other.to_amps
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Current.from_amps(self.to_amps / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@amps} A"
  end
end


class Volume
  include Comparable
  include ScalarLeftMultiplication

  US_GAL = 3.785411784
  IMP_GAL = 4.54609

  private_class_method :new

  def initialize(l)
    val = l.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @l = val
  end

  def self.from_liters(v)
    return new(v)
  end

  def self.from_ml(v)
    return new(v / 1000.0)
  end

  def self.from_us_gallons(v)
    return new(v * US_GAL)
  end

  def self.from_imp_gallons(v)
    return new(v * IMP_GAL)
  end

  def to_liters
    return @l
  end

  def to_ml
    return @l * 1000.0
  end

  def to_us_gallons
    return @l / US_GAL
  end

  def to_imp_gallons
    return @l / IMP_GAL
  end

  def <=>(other)
    return nil unless other.is_a?(Volume)
    return self.to_liters <=> other.to_liters
  end

  def +(other)
    case other
    when Volume
      return Volume.from_liters(self.to_liters + other.to_liters)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Volume
      return Volume.from_liters(self.to_liters - other.to_liters)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Volume.from_liters(self.to_liters * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Volume
      raise ArgumentError, "Division by zero" if other.to_liters == 0
      return self.to_liters / other.to_liters
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Volume.from_liters(self.to_liters / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@l} L"
  end
end


class Time
  include Comparable
  include ScalarLeftMultiplication

  private_class_method :new

  def initialize(s)
    val = s.to_f
    raise ArgumentError if val.nan? || val < 0 || val.infinite?
    @s = val
  end

  def self.from_seconds(v)
    return new(v)
  end

  def self.from_minutes(v)
    return new(v * 60.0)
  end

  def self.from_hours(v)
    return new(v * 3600.0)
  end

  def to_seconds
    return @s
  end

  def to_minutes
    return @s / 60.0
  end

  def to_hours
    return @s / 3600.0
  end

  def <=>(other)
    return nil unless other.is_a?(Time)
    return self.to_seconds <=> other.to_seconds
  end

  def +(other)
    case other
    when Time
      return Time.from_seconds(self.to_seconds + other.to_seconds)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Time
      return Time.from_seconds(self.to_seconds - other.to_seconds)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Numeric
      return Time.from_seconds(self.to_seconds * other)
    when Speed
      return Distance.from_meters(self.to_seconds * other.to_ms)
    when Acceleration
      return Speed.from_ms(self.to_seconds * other.to_ms2)
    when Power
      return Energy.from_joules(other.to_kw * 1000.0 * self.to_seconds)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Time
      raise ArgumentError, "Division by zero" if other.to_seconds == 0
      return self.to_seconds / other.to_seconds
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Time.from_seconds(self.to_seconds / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@s} s"
  end
end


class Acceleration
  include Comparable
  include ScalarLeftMultiplication

  private_class_method :new

  def initialize(a)
    val = a.to_f
    raise ArgumentError if val.nan? || val.infinite?
    @a = val
  end

  def self.from_speed_and_time(s, t)
    raise ArgumentError if t.to_seconds == 0
    return new(s.to_ms / t.to_seconds)
  end

  def self.from_ms2(a)
    return new(a)
  end

  def to_ms2
    return @a
  end

  def <=>(other)
    return nil unless other.is_a?(Acceleration)
    return self.to_ms2 <=> other.to_ms2
  end

  def +(other)
    case other
    when Acceleration
      return Acceleration.from_ms2(self.to_ms2 + other.to_ms2)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def -(other)
    case other
    when Acceleration
      return Acceleration.from_ms2(self.to_ms2 - other.to_ms2)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def *(other)
    case other
    when Time
      return Speed.from_ms(self.to_ms2 * other.to_seconds)
    when Numeric
      return Acceleration.from_ms2(self.to_ms2 * other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def /(other)
    case other
    when Acceleration
      raise ArgumentError, "Division by zero" if other.to_ms2 == 0
      return self.to_ms2 / other.to_ms2
    when Numeric
      raise ArgumentError, "Division by zero" if other == 0
      return Acceleration.from_ms2(self.to_ms2 / other)
    else
      raise ArgumentError, "Unsupported type: #{other.class}"
    end
  end

  def to_s
    return "#{@a} m/s^2"
  end
end
