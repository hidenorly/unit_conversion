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

import 'dart:math' as math;

class Speed implements Comparable<Speed> {
  final double _ms;
  static const double convert_kmh_ms = 3.6;
  static const double convert_mph_ms = 0.44704;

  Speed._(this._ms) {
    if (_ms.isNaN || _ms < 0 || _ms.isInfinite) {
      throw ArgumentError('Speed must be a non-negative finite number');
    }
  }

  Speed.fromMs(double value) : this._(value);
  Speed.fromKmH(double value) : this._(value / convert_kmh_ms);
  Speed.fromMph(double value) : this._(value * convert_mph_ms);

  double get toKmH => _ms * convert_kmh_ms;
  double get toMph => _ms / convert_mph_ms;
  double get toMs => _ms;

  @override
  int compareTo(Speed other) => _ms.compareTo(other._ms);

  @override
  bool operator ==(Object other) => other is Speed && _ms == other._ms;

  @override
  int get hashCode => _ms.hashCode;

  bool operator <(Speed other) => _ms < other._ms;
  bool operator <=(Speed other) => _ms <= other._ms;
  bool operator >(Speed other) => _ms > other._ms;
  bool operator >=(Speed other) => _ms >= other._ms;
}


class Temperature implements Comparable<Temperature> {
  final double _celsius;
  static const double _fOffset = 32.0;
  static const double _fFactor = 1.8;
  static const double _kOffset = 273.15;
  static const double _absoluteZeroC = -273.15;

  Temperature._(this._celsius) {
    if (_celsius.isNaN || _celsius < _absoluteZeroC || _celsius.isInfinite) {
      throw ArgumentError('Temperature below absolute zero');
    }
  }

  Temperature.fromCelsius(double v) : this._(v);
  Temperature.fromFahrenheit(double v) : this._((v - _fOffset) / _fFactor);
  Temperature.fromKelvin(double v) : this._(v - _kOffset);

  double get toCelsius => _celsius;
  double get toFahrenheit => _celsius * _fFactor + _fOffset;
  double get toKelvin => _celsius + _kOffset;

  @override
  int compareTo(Temperature other) => _celsius.compareTo(other._celsius);

  @override
  bool operator ==(Object other) =>
      other is Temperature && _celsius == other._celsius;

  @override
  int get hashCode => _celsius.hashCode;

  bool operator <(Temperature other) => _celsius < other._celsius;
  bool operator <=(Temperature other) => _celsius <= other._celsius;
  bool operator >(Temperature other) => _celsius > other._celsius;
  bool operator >=(Temperature other) => _celsius >= other._celsius;
}


class Mass implements Comparable<Mass> {
  final double _kg;
  static const double _gToKg = 0.001;
  static const double _lbToKg = 0.45359237;
  static const double _ozToKg = 0.028349523125;

  Mass._(this._kg) {
    if (_kg.isNaN || _kg < 0 || _kg.isInfinite) {
      throw ArgumentError('Mass must be a non-negative finite number');
    }
  }

  Mass.fromKg(double v) : this._(v);
  Mass.fromGram(double v) : this._(v * _gToKg);
  Mass.fromLb(double v) : this._(v * _lbToKg);
  Mass.fromOz(double v) : this._(v * _ozToKg);

  double get toKg => _kg;
  double get toGram => _kg / _gToKg;
  double get toLb => _kg / _lbToKg;
  double get toOz => _kg / _ozToKg;

  @override
  int compareTo(Mass other) => _kg.compareTo(other._kg);

  @override
  bool operator ==(Object other) => other is Mass && _kg == other._kg;

  @override
  int get hashCode => _kg.hashCode;

  bool operator <(Mass other) => _kg < other._kg;
  bool operator <=(Mass other) => _kg <= other._kg;
  bool operator >(Mass other) => _kg > other._kg;
  bool operator >=(Mass other) => _kg >= other._kg;
}


class Distance implements Comparable<Distance> {
  final double _meters;
  static const double _kmToM = 1000.0;
  static const double _mileToM = 1609.344;
  static const double _ftToM = 0.3048;
  static const double _inToM = 0.0254;
  static const double _mmToM = 0.001;

  Distance._(this._meters) {
    if (_meters.isNaN || _meters < 0 || _meters.isInfinite) {
      throw ArgumentError('Invalid distance');
    }
  }

  Distance.fromMeters(double v) : this._(v);
  Distance.fromKm(double v) : this._(v * _kmToM);
  Distance.fromMile(double v) : this._(v * _mileToM);
  Distance.fromFeet(double v) : this._(v * _ftToM);
  Distance.fromInch(double v) : this._(v * _inToM);
  Distance.fromMm(double v) : this._(v * _mmToM);

  double get toMeters => _meters;
  double get toKm => _meters / _kmToM;
  double get toMile => _meters / _mileToM;
  double get toFeet => _meters / _ftToM;
  double get toInch => _meters / _inToM;
  double get toMm => _meters / _mmToM;

  @override
  int compareTo(Distance other) => _meters.compareTo(other._meters);

  @override
  bool operator ==(Object other) =>
      other is Distance && _meters == other._meters;

  @override
  int get hashCode => _meters.hashCode;

  bool operator <(Distance other) => _meters < other._meters;
  bool operator <=(Distance other) => _meters <= other._meters;
  bool operator >(Distance other) => _meters > other._meters;
  bool operator >=(Distance other) => _meters >= other._meters;
}


class Pressure implements Comparable<Pressure> {
  final double _kpa;
  static const double _barToKpa = 100.0;
  static const double _psiToKpa = 6.894757293168361;

  Pressure._(this._kpa) {
    if (_kpa.isNaN || _kpa < 0 || _kpa.isInfinite) {
      throw ArgumentError('Pressure must be a non-negative finite number');
    }
  }

  Pressure.fromKpa(double v) : this._(v);
  Pressure.fromBar(double v) : this._(v * _barToKpa);
  Pressure.fromPsi(double v) : this._(v * _psiToKpa);

  double get toKpa => _kpa;
  double get toBar => _kpa / _barToKpa;
  double get toPsi => _kpa / _psiToKpa;

  @override
  int compareTo(Pressure other) => _kpa.compareTo(other._kpa);

  @override
  bool operator ==(Object other) => other is Pressure && _kpa == other._kpa;

  @override
  int get hashCode => _kpa.hashCode;

  bool operator <(Pressure other) => _kpa < other._kpa;
  bool operator <=(Pressure other) => _kpa <= other._kpa;
  bool operator >(Pressure other) => _kpa > other._kpa;
  bool operator >=(Pressure other) => _kpa >= other._kpa;
}


class Power implements Comparable<Power> {
  final double _kw;
  static const double _psToKw = 0.73549875;
  static const double _hpToKw = 0.7456998715822702;

  Power._(this._kw) {
    if (_kw.isNaN || _kw < 0 || _kw.isInfinite) {
      throw ArgumentError('Power must be a non-negative finite number');
    }
  }

  Power.fromKw(double v) : this._(v);
  Power.fromPs(double v) : this._(v * _psToKw);
  Power.fromHp(double v) : this._(v * _hpToKw);

  double get toKw => _kw;
  double get toPs => _kw / _psToKw;
  double get toHp => _kw / _hpToKw;

  @override
  int compareTo(Power other) => _kw.compareTo(other._kw);

  @override
  bool operator ==(Object other) => other is Power && _kw == other._kw;

  @override
  int get hashCode => _kw.hashCode;

  bool operator <(Power other) => _kw < other._kw;
  bool operator <=(Power other) => _kw <= other._kw;
  bool operator >(Power other) => _kw > other._kw;
  bool operator >=(Power other) => _kw >= other._kw;
}


class Torque implements Comparable<Torque> {
  final double _nm;
  static const double _kgfmToNm = 9.80665;
  static const double _lbftToNm = 1.3558179483314003;

  Torque._(this._nm) {
    if (_nm.isNaN || _nm < 0 || _nm.isInfinite) {
      throw ArgumentError("Invalid torque");
    }
  }

  Torque.fromNm(double v) : this._(v);
  Torque.fromKgfm(double v) : this._(v * _kgfmToNm);
  Torque.fromLbft(double v) : this._(v * _lbftToNm);

  double get toNm => _nm;
  double get toKgfm => _nm / _kgfmToNm;
  double get toLbft => _nm / _lbftToNm;

  @override
  int compareTo(Torque other) => _nm.compareTo(other._nm);

  @override
  bool operator ==(Object other) => other is Torque && _nm == other._nm;

  @override
  int get hashCode => _nm.hashCode;

  bool operator <(Torque other) => _nm < other._nm;
  bool operator <=(Torque other) => _nm <= other._nm;
  bool operator >(Torque other) => _nm > other._nm;
  bool operator >=(Torque other) => _nm >= other._nm;
}


class Angle implements Comparable<Angle> {
  final double _rad;
  static const double _degToRad = math.pi / 180.0;
  static const double _twoPi = math.pi * 2.0;

  Angle._(this._rad) {
    if (_rad.isNaN || _rad.isInfinite) {
      throw ArgumentError('Angle must be finite');
    }
  }

  Angle.fromRadians(double v) : this._(v);
  Angle.fromDegrees(double v) : this._(v * _degToRad);

  double get toRadians => _rad;
  double get toDegrees => _rad / _degToRad;

  Angle normalizeRadians() {
    double normalized = _rad % _twoPi;
    if (normalized < 0.0) {
      normalized += _twoPi;
    }
    return Angle._(normalized);
  }

  Angle normalizeDegrees() {
    double deg = toDegrees % 360.0;
    if (deg < 0.0) {
      deg += 360.0;
    }
    return Angle.fromDegrees(deg);
  }

  Angle normalizedSigned() {
    double r = (_rad + math.pi) % _twoPi;
    if (r < 0.0) {
      r += _twoPi;
    }
    return Angle._(r - math.pi);
  }

  @override
  int compareTo(Angle other) => _rad.compareTo(other._rad);

  @override
  bool operator ==(Object other) => other is Angle && _rad == other._rad;

  @override
  int get hashCode => _rad.hashCode;

  bool operator <(Angle other) => _rad < other._rad;
  bool operator <=(Angle other) => _rad <= other._rad;
  bool operator >(Angle other) => _rad > other._rad;
  bool operator >=(Angle other) => _rad >= other._rad;
}


class Efficiency implements Comparable<Efficiency> {
  final double _kml;
  static const double _mpgToKml = 0.425143707430272;
  static const double _mpgImpToKml = 0.3540061899346471;

  Efficiency._(this._kml) {
    if (_kml <= 0 || _kml.isNaN || _kml.isInfinite) {
      throw ArgumentError('Must be positive');
    }
  }

  Efficiency.fromKml(double v) : this._(v);
  Efficiency.fromL100km(double v)
      : this._(100.0 / _validateL100km(v));

  static double _validateL100km(double v) {
    if (v.isNaN || v.isInfinite || v <= 0.0) {
      throw ArgumentError('L/100km must be finite and positive');
    }
    return v;
  }

  Efficiency.fromMpg(double v) : this._(v * _mpgToKml);
  Efficiency.fromMpgUs(double v) : this._(v * _mpgToKml);
  Efficiency.fromMpgImp(double v) : this._(v * _mpgImpToKml);

  double get toKml => _kml;
  double get toL100km => 100.0 / _kml;
  double get toMpg => _kml / _mpgToKml;
  double get toMpgUs => _kml / _mpgToKml;
  double get toMpgImp => _kml / _mpgImpToKml;

  @override
  int compareTo(Efficiency other) => _kml.compareTo(other._kml);

  @override
  bool operator ==(Object other) =>
      other is Efficiency && _kml == other._kml;

  @override
  int get hashCode => _kml.hashCode;

  bool operator <(Efficiency other) => _kml < other._kml;
  bool operator <=(Efficiency other) => _kml <= other._kml;
  bool operator >(Efficiency other) => _kml > other._kml;
  bool operator >=(Efficiency other) => _kml >= other._kml;
}


class EvEfficiency implements Comparable<EvEfficiency> {
  final double _kmPerKwh;
  static const double _mileToKm = 1.609344;

  EvEfficiency._(this._kmPerKwh) {
    if (_kmPerKwh <= 0 || _kmPerKwh.isNaN || _kmPerKwh.isInfinite) {
      throw ArgumentError('Must be positive');
    }
  }

  EvEfficiency.fromKmkWh(double v) : this._(v);
  EvEfficiency.fromWhkm(double v)
      : this._(1000.0 / _validateWhkm(v));

  static double _validateWhkm(double v) {
    if (v.isNaN || v.isInfinite || v <= 0.0) {
      throw ArgumentError('Wh/km must be finite and positive');
    }
    return v;
  }
  EvEfficiency.fromKwh100km(double v)
      : this._(100.0 / _validateKwh100km(v));

  static double _validateKwh100km(double v) {
    if (v.isNaN || v.isInfinite || v <= 0.0) {
      throw ArgumentError('kWh/100km must be finite and positive');
    }
    return v;
  }

  EvEfficiency.fromMpKwh(double v) : this._(v * _mileToKm);

  double get toKmkWh => _kmPerKwh;
  double get toWhkm => 1000.0 / _kmPerKwh;
  double get toKwh100km => 100.0 / _kmPerKwh;
  double get toMpKwh => _kmPerKwh / _mileToKm;

  @override
  int compareTo(EvEfficiency other) =>
      _kmPerKwh.compareTo(other._kmPerKwh);

  @override
  bool operator ==(Object other) =>
      other is EvEfficiency && _kmPerKwh == other._kmPerKwh;

  @override
  int get hashCode => _kmPerKwh.hashCode;

  bool operator <(EvEfficiency other) => _kmPerKwh < other._kmPerKwh;
  bool operator <=(EvEfficiency other) => _kmPerKwh <= other._kmPerKwh;
  bool operator >(EvEfficiency other) => _kmPerKwh > other._kmPerKwh;
  bool operator >=(EvEfficiency other) => _kmPerKwh >= other._kmPerKwh;
}


class Energy implements Comparable<Energy> {
  final double _joules;
  static const double _whToJoules = 3600.0;
  static const double _kwhToJoules = 3600000.0;

  Energy._(this._joules) {
    if (_joules.isNaN || _joules < 0 || _joules.isInfinite) {
      throw ArgumentError('Energy must be a non-negative finite number');
    }
  }

  Energy.fromJoules(double v) : this._(v);
  Energy.fromWh(double v) : this._(v * _whToJoules);
  Energy.fromKwh(double v) : this._(v * _kwhToJoules);

  double get toJoules => _joules;
  double get toWh => _joules / _whToJoules;
  double get toKwh => _joules / _kwhToJoules;

  @override
  int compareTo(Energy other) => _joules.compareTo(other._joules);

  @override
  bool operator ==(Object other) => other is Energy && _joules == other._joules;

  @override
  int get hashCode => _joules.hashCode;

  bool operator <(Energy other) => _joules < other._joules;
  bool operator <=(Energy other) => _joules <= other._joules;
  bool operator >(Energy other) => _joules > other._joules;
  bool operator >=(Energy other) => _joules >= other._joules;

  @override
  String toString() => '$_joules J';
}


class Voltage implements Comparable<Voltage> {
  final double _volts;
  static const double _mvToVolts = 0.001;
  static const double _kvToVolts = 1000.0;

  Voltage._(this._volts) {
    if (_volts.isNaN || _volts < 0 || _volts.isInfinite) {
      throw ArgumentError('Voltage must be a non-negative finite number');
    }
  }

  Voltage.fromVolts(double v) : this._(v);
  Voltage.fromMillivolts(double v) : this._(v * _mvToVolts);
  Voltage.fromKilovolts(double v) : this._(v * _kvToVolts);

  double get toVolts => _volts;
  double get toMillivolts => _volts / _mvToVolts;
  double get toKilovolts => _volts / _kvToVolts;

  @override
  int compareTo(Voltage other) => _volts.compareTo(other._volts);

  @override
  bool operator ==(Object other) => other is Voltage && _volts == other._volts;

  @override
  int get hashCode => _volts.hashCode;

  bool operator <(Voltage other) => _volts < other._volts;
  bool operator <=(Voltage other) => _volts <= other._volts;
  bool operator >(Voltage other) => _volts > other._volts;
  bool operator >=(Voltage other) => _volts >= other._volts;

  @override
  String toString() => '$_volts V';
}


class Current implements Comparable<Current> {
  final double _amps;
  static const double _maToAmps = 0.001;

  Current._(this._amps) {
    if (_amps.isNaN || _amps.isInfinite) {
      throw ArgumentError('Current must be a finite number');
    }
  }

  Current.fromAmps(double v) : this._(v);
  Current.fromMilliamps(double v) : this._(v * _maToAmps);

  double get toAmps => _amps;
  double get toMilliamps => _amps / _maToAmps;

  @override
  int compareTo(Current other) => _amps.compareTo(other._amps);

  @override
  bool operator ==(Object other) => other is Current && _amps == other._amps;

  @override
  int get hashCode => _amps.hashCode;

  bool operator <(Current other) => _amps < other._amps;
  bool operator <=(Current other) => _amps <= other._amps;
  bool operator >(Current other) => _amps > other._amps;
  bool operator >=(Current other) => _amps >= other._amps;

  @override
  String toString() => '$_amps A';
}


class Volume implements Comparable<Volume> {
  final double _l;
  static const double _usGal = 3.785411784;
  static const double _impGal = 4.54609;

  Volume._(this._l) {
    if (_l.isNaN || _l < 0 || _l.isInfinite) {
      throw ArgumentError(
          'Volume must be a non-negative finite number');
    }
  }

  Volume.fromLiters(double v) : this._(v);
  Volume.fromMl(double v) : this._(v / 1000.0);
  Volume.fromUsGallons(double v) : this._(v * _usGal);
  Volume.fromImpGallons(double v) : this._(v * _impGal);

  double get toLiters => _l;
  double get toMl => _l * 1000.0;
  double get toUsGallons => _l / _usGal;
  double get toImpGallons => _l / _impGal;

  @override
  int compareTo(Volume other) => _l.compareTo(other._l);

  @override
  bool operator ==(Object other) => other is Volume && _l == other._l;

  @override
  int get hashCode => _l.hashCode;

  bool operator <(Volume other) => _l < other._l;
  bool operator <=(Volume other) => _l <= other._l;
  bool operator >(Volume other) => _l > other._l;
  bool operator >=(Volume other) => _l >= other._l;
}


class Time implements Comparable<Time> {
  final double _s;

  Time._(this._s) {
    if (_s.isNaN || _s < 0 || _s.isInfinite) {
      throw ArgumentError('Invalid Time');
    }
  }

  factory Time.fromSeconds(double v) => Time._(v);
  factory Time.fromMinutes(double v) => Time._(v * 60.0);
  factory Time.fromHours(double v) => Time._(v * 3600.0);

  double get toSeconds => _s;
  double get toMinutes => _s / 60.0;
  double get toHours => _s / 3600.0;

  @override
  int compareTo(Time other) => _s.compareTo(other._s);

  @override
  bool operator ==(Object other) => other is Time && _s == other._s;

  @override
  int get hashCode => _s.hashCode;

  bool operator <(Time other) => _s < other._s;
  bool operator <=(Time other) => _s <= other._s;
  bool operator >(Time other) => _s > other._s;
  bool operator >=(Time other) => _s >= other._s;
}


class Acceleration implements Comparable<Acceleration> {
  final double _ms2;

  Acceleration.fromMs2(double ms2) : _ms2 = ms2 {
    if (ms2.isNaN || ms2.isInfinite) {
      throw ArgumentError('Acceleration must be finite');
    }
  }

  factory Acceleration.fromSpeedAndTime(Speed s, Time t) {
    if (t.toSeconds == 0.0) {
      throw ArgumentError('Time cannot be zero');
    }
    return Acceleration.fromMs2(s.toMs / t.toSeconds);
  }

  double get toMs2 => _ms2;

  @override
  int compareTo(Acceleration other) => _ms2.compareTo(other._ms2);

  @override
  bool operator ==(Object other) =>
      other is Acceleration && _ms2 == other._ms2;

  @override
  int get hashCode => _ms2.hashCode;

  bool operator <(Acceleration other) => _ms2 < other._ms2;
  bool operator <=(Acceleration other) => _ms2 <= other._ms2;
  bool operator >(Acceleration other) => _ms2 > other._ms2;
  bool operator >=(Acceleration other) => _ms2 >= other._ms2;
}


extension AccelMul on Acceleration {
  dynamic operator *(dynamic other) {
    if (other is Time) {
      if (other.toSeconds < 0) {
        throw ArgumentError('Time cannot be negative');
      }
      return Speed.fromMs(this.toMs2 * other.toSeconds);
    } else if (other is num) {
      return Acceleration.fromMs2(
          this.toMs2 * other.toDouble());
    }
    throw ArgumentError('Unsupported type for multiplication');
  }
}

extension NumToAccelerationMul on num {
  Acceleration operator *(Acceleration acc) {
    return Acceleration.fromMs2(
        acc.toMs2 * this.toDouble());
  }
}

extension AccelerationOps on Acceleration {
  Acceleration operator +(Acceleration other) {
    return Acceleration.fromMs2(
        this.toMs2 + other.toMs2);
  }

  Acceleration operator -(Acceleration other) {
    return Acceleration.fromMs2(
        this.toMs2 - other.toMs2);
  }

  dynamic operator /(dynamic other) {
    if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Acceleration.fromMs2(
          this.toMs2 / other.toDouble());
    } else if (other is Acceleration) {
      if (other.toMs2 == 0.0) {
        throw ArgumentError('Acceleration cannot be zero');
      }
      return this.toMs2 / other.toMs2;
    }
    throw ArgumentError('Unsupported type for division');
  }
}


extension SpeedMul on Speed {
  dynamic operator *(dynamic other) {
    if (other is Time) {
      if (other.toSeconds < 0) {
        throw ArgumentError('Time cannot be negative');
      }
      return Distance.fromMeters(
          this.toMs * other.toSeconds);
    } else if (other is num) {
      return Speed.fromMs(
          this.toMs * other.toDouble());
    }
    throw ArgumentError('Unsupported type for multiplication');
  }
}

extension NumToSpeedMul on num {
  Speed operator *(Speed speed) {
    return Speed.fromMs(
        speed.toMs * this.toDouble());
  }
}

extension SpeedSub on Speed {
  Speed operator -(Speed other) =>
      Speed.fromMs(this.toMs - other.toMs);
}

extension SpeedAdd on Speed {
  Speed operator +(Speed other) =>
      Speed.fromMs(this.toMs + other.toMs);
}

extension SpeedDiv on Speed {
  dynamic operator /(dynamic other) {
    if (other is Time) {
      if (other.toSeconds == 0.0) {
        throw ArgumentError('Time cannot be zero');
      }
      return Acceleration.fromMs2(
          this.toMs / other.toSeconds);
    } else if (other is Acceleration) {
      if (other.toMs2 == 0.0) {
        throw ArgumentError('Acceleration cannot be zero');
      }
      return Time.fromSeconds(
          this.toMs / other.toMs2);
    } else if (other is Speed) {
      if (other.toMs == 0.0) {
        throw ArgumentError('Speed cannot be zero');
      }
      return this.toMs / other.toMs;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Speed.fromMs(
          this.toMs / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}


extension DistanceOps on Distance {
  Distance operator +(Distance other) =>
      Distance.fromMeters(this.toMeters + other.toMeters);

  Distance operator -(Distance other) =>
      Distance.fromMeters(this.toMeters - other.toMeters);

  dynamic operator *(num scalar) {
    return Distance.fromMeters(
        this.toMeters * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Time) {
      if (other.toSeconds == 0.0) {
        throw ArgumentError('Time cannot be zero');
      }
      return Speed.fromMs(
          this.toMeters / other.toSeconds);
    } else if (other is Speed) {
      if (other.toMs == 0.0) {
        throw ArgumentError('Speed cannot be zero');
      }
      return Time.fromSeconds(
          this.toMeters / other.toMs);
    } else if (other is Distance) {
      if (other.toMeters == 0.0) {
        throw ArgumentError('Distance cannot be zero');
      }
      return this.toMeters / other.toMeters;
    } else if (other is EvEfficiency) {
      return Energy.fromJoules(
          this.toKm / other.toKmkWh * 3600000.0);
    } else if (other is Energy) {
      if (other.toJoules == 0.0) {
        throw ArgumentError('Energy cannot be zero');
      }
      return EvEfficiency.fromKmkWh(
          this.toKm / other.toKwh);
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Distance.fromMeters(
          this.toMeters / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToDistanceMul on num {
  Distance operator *(Distance distance) {
    return Distance.fromMeters(
        distance.toMeters * this.toDouble());
  }
}


extension TimeOps on Time {
  Time operator +(Time other) =>
      Time.fromSeconds(this.toSeconds + other.toSeconds);

  Time operator -(Time other) =>
      Time.fromSeconds(this.toSeconds - other.toSeconds);

  dynamic operator *(dynamic other) {
    if (other is num) {
      return Time.fromSeconds(
          this.toSeconds * other.toDouble());
    } else if (other is Speed) {
      return Distance.fromMeters(
          this.toSeconds * other.toMs);
    } else if (other is Power) {
      return Energy.fromJoules(
          other.toKw * 1000.0 * this.toSeconds);
    }
    throw ArgumentError('Unsupported type for multiplication');
  }

  dynamic operator /(dynamic other) {
    if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Time.fromSeconds(
          this.toSeconds / other.toDouble());
    } else if (other is Acceleration) {
      if (other.toMs2 == 0.0) {
        throw ArgumentError('Acceleration cannot be zero');
      }
      return Speed.fromMs(
          this.toSeconds / other.toMs2);
    } else if (other is Time) {
      if (other.toSeconds == 0.0) {
        throw ArgumentError('Time cannot be zero');
      }
      return this.toSeconds / other.toSeconds;
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToTimeMul on num {
  Time operator *(Time time) {
    return Time.fromSeconds(
        time.toSeconds * this.toDouble());
  }
}


extension MassOps on Mass {
  Mass operator +(Mass other) =>
      Mass.fromKg(this.toKg + other.toKg);

  Mass operator -(Mass other) =>
      Mass.fromKg(this.toKg - other.toKg);

  dynamic operator *(num scalar) {
    return Mass.fromKg(
        this.toKg * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Mass) {
      if (other.toKg == 0.0) {
        throw ArgumentError('Mass cannot be zero');
      }
      return this.toKg / other.toKg;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Mass.fromKg(
          this.toKg / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToMassMul on num {
  Mass operator *(Mass mass) {
    return Mass.fromKg(
        mass.toKg * this.toDouble());
  }
}


extension PressureOps on Pressure {
  Pressure operator +(Pressure other) {
    return Pressure.fromKpa(
        this.toKpa + other.toKpa);
  }

  Pressure operator -(Pressure other) {
    return Pressure.fromKpa(
        this.toKpa - other.toKpa);
  }

  dynamic operator *(num scalar) {
    return Pressure.fromKpa(
        this.toKpa * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Pressure) {
      if (other.toKpa == 0.0) {
        throw ArgumentError('Pressure cannot be zero');
      }
      return this.toKpa / other.toKpa;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Pressure.fromKpa(
          this.toKpa / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToPressureMul on num {
  Pressure operator *(Pressure pressure) {
    return Pressure.fromKpa(
        pressure.toKpa * this.toDouble());
  }
}


extension PowerOps on Power {
  Power operator +(Power other) {
    return Power.fromKw(
        this.toKw + other.toKw);
  }

  Power operator -(Power other) {
    return Power.fromKw(
        this.toKw - other.toKw);
  }

  dynamic operator *(dynamic other) {
    if (other is num) {
      return Power.fromKw(
          this.toKw * other.toDouble());
    } else if (other is Time) {
      return Energy.fromJoules(
          this.toKw * 1000.0 * other.toSeconds);
    }
    throw ArgumentError('Unsupported type for multiplication');
  }

  dynamic operator /(dynamic other) {
    if (other is Power) {
      if (other.toKw == 0.0) {
        throw ArgumentError('Power cannot be zero');
      }
      return this.toKw / other.toKw;
    } else if (other is Voltage) {
      if (other.toVolts == 0.0) {
        throw ArgumentError('Voltage cannot be zero');
      }
      return Current.fromAmps(
          this.toKw * 1000.0 / other.toVolts);
    } else if (other is Current) {
      if (other.toAmps == 0.0) {
        throw ArgumentError('Current cannot be zero');
      }
      return Voltage.fromVolts(
          this.toKw * 1000.0 / other.toAmps);
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Power.fromKw(
          this.toKw / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToPowerMul on num {
  Power operator *(Power power) {
    return Power.fromKw(
        power.toKw * this.toDouble());
  }
}


extension TorqueOps on Torque {
  Torque operator +(Torque other) {
    return Torque.fromNm(
        this.toNm + other.toNm);
  }

  Torque operator -(Torque other) {
    return Torque.fromNm(
        this.toNm - other.toNm);
  }

  dynamic operator *(num scalar) {
    return Torque.fromNm(
        this.toNm * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Torque) {
      if (other.toNm == 0.0) {
        throw ArgumentError('Torque cannot be zero');
      }
      return this.toNm / other.toNm;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Torque.fromNm(
          this.toNm / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToTorqueMul on num {
  Torque operator *(Torque torque) {
    return Torque.fromNm(
        torque.toNm * this.toDouble());
  }
}


extension AngleOps on Angle {
  Angle operator +(Angle other) {
    return Angle.fromRadians(
        this.toRadians + other.toRadians);
  }

  Angle operator -(Angle other) {
    return Angle.fromRadians(
        this.toRadians - other.toRadians);
  }

  dynamic operator *(num scalar) {
    return Angle.fromRadians(
        this.toRadians * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Angle) {
      if (other.toRadians == 0.0) {
        throw ArgumentError('Angle cannot be zero');
      }
      return this.toRadians / other.toRadians;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Angle.fromRadians(
          this.toRadians / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToAngleMul on num {
  Angle operator *(Angle angle) {
    return Angle.fromRadians(
        angle.toRadians * this.toDouble());
  }
}


extension EfficiencyOps on Efficiency {
  dynamic operator *(num scalar) {
    return Efficiency.fromKml(
        this.toKml * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Efficiency) {
      if (other.toKml == 0.0) {
        throw ArgumentError('Efficiency cannot be zero');
      }
      return this.toKml / other.toKml;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Efficiency.fromKml(
          this.toKml / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToEfficiencyMul on num {
  Efficiency operator *(Efficiency efficiency) {
    return Efficiency.fromKml(
        efficiency.toKml * this.toDouble());
  }
}


extension EvEfficiencyOps on EvEfficiency {
  dynamic operator *(dynamic other) {
    if (other is num) {
      return EvEfficiency.fromKmkWh(
          this.toKmkWh * other.toDouble());
    } else if (other is Energy) {
      return Distance.fromMeters(
          other.toKwh * this.toKmkWh * 1000.0);
    }
    throw ArgumentError('Unsupported type for multiplication');
  }

  dynamic operator /(dynamic other) {
    if (other is EvEfficiency) {
      if (other.toKmkWh == 0.0) {
        throw ArgumentError('EvEfficiency cannot be zero');
      }
      return this.toKmkWh / other.toKmkWh;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return EvEfficiency.fromKmkWh(
          this.toKmkWh / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToEvEfficiencyMul on num {
  EvEfficiency operator *(EvEfficiency efficiency) {
    return EvEfficiency.fromKmkWh(
        efficiency.toKmkWh * this.toDouble());
  }
}

extension EnergyOps on Energy {
  Energy operator +(Energy other) =>
      Energy.fromJoules(this.toJoules + other.toJoules);

  Energy operator -(Energy other) =>
      Energy.fromJoules(this.toJoules - other.toJoules);

  dynamic operator *(dynamic other) {
    if (other is num) {
      return Energy.fromJoules(
          this.toJoules * other.toDouble());
    } else if (other is EvEfficiency) {
      return Distance.fromMeters(
          this.toKwh * other.toKmkWh * 1000.0);
    }
    throw ArgumentError('Unsupported type for multiplication');
  }

  dynamic operator /(dynamic other) {
    if (other is Power) {
      if (other.toKw == 0.0) {
        throw ArgumentError('Power cannot be zero');
      }
      return Time.fromSeconds(
          this.toJoules / (other.toKw * 1000.0));
    } else if (other is Time) {
      if (other.toSeconds == 0.0) {
        throw ArgumentError('Time cannot be zero');
      }
      return Power.fromKw(
          this.toJoules / other.toSeconds / 1000.0);
    } else if (other is Energy) {
      if (other.toJoules == 0.0) {
        throw ArgumentError('Energy cannot be zero');
      }
      return this.toJoules / other.toJoules;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Energy.fromJoules(
          this.toJoules / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToEnergyMul on num {
  Energy operator *(Energy energy) {
    return Energy.fromJoules(
        energy.toJoules * this.toDouble());
  }
}

extension VoltageOps on Voltage {
  Voltage operator +(Voltage other) =>
      Voltage.fromVolts(this.toVolts + other.toVolts);

  Voltage operator -(Voltage other) =>
      Voltage.fromVolts(this.toVolts - other.toVolts);

  dynamic operator *(dynamic other) {
    if (other is num) {
      return Voltage.fromVolts(
          this.toVolts * other.toDouble());
    } else if (other is Current) {
      return Power.fromKw(
          this.toVolts * other.toAmps / 1000.0);
    }
    throw ArgumentError('Unsupported type for multiplication');
  }

  dynamic operator /(dynamic other) {
    if (other is Voltage) {
      if (other.toVolts == 0.0) {
        throw ArgumentError('Voltage cannot be zero');
      }
      return this.toVolts / other.toVolts;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Voltage.fromVolts(
          this.toVolts / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToVoltageMul on num {
  Voltage operator *(Voltage voltage) {
    return Voltage.fromVolts(
        voltage.toVolts * this.toDouble());
  }
}

extension CurrentOps on Current {
  Current operator +(Current other) =>
      Current.fromAmps(this.toAmps + other.toAmps);

  Current operator -(Current other) =>
      Current.fromAmps(this.toAmps - other.toAmps);

  dynamic operator *(dynamic other) {
    if (other is num) {
      return Current.fromAmps(
          this.toAmps * other.toDouble());
    } else if (other is Voltage) {
      return Power.fromKw(
          other.toVolts * this.toAmps / 1000.0);
    }
    throw ArgumentError('Unsupported type for multiplication');
  }

  dynamic operator /(dynamic other) {
    if (other is Current) {
      if (other.toAmps == 0.0) {
        throw ArgumentError('Current cannot be zero');
      }
      return this.toAmps / other.toAmps;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Current.fromAmps(
          this.toAmps / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToCurrentMul on num {
  Current operator *(Current current) {
    return Current.fromAmps(
        current.toAmps * this.toDouble());
  }
}




extension VolumeOps on Volume {
  Volume operator +(Volume other) {
    return Volume.fromLiters(
        this.toLiters + other.toLiters);
  }

  Volume operator -(Volume other) {
    return Volume.fromLiters(
        this.toLiters - other.toLiters);
  }

  dynamic operator *(num scalar) {
    return Volume.fromLiters(
        this.toLiters * scalar.toDouble());
  }

  dynamic operator /(dynamic other) {
    if (other is Volume) {
      if (other.toLiters == 0.0) {
        throw ArgumentError('Volume cannot be zero');
      }
      return this.toLiters / other.toLiters;
    } else if (other is num) {
      if (other.toDouble() == 0.0) {
        throw ArgumentError('Division by zero');
      }
      return Volume.fromLiters(
          this.toLiters / other.toDouble());
    }
    throw ArgumentError('Unsupported type for division');
  }
}

extension NumToVolumeMul on num {
  Volume operator *(Volume volume) {
    return Volume.fromLiters(
        volume.toLiters * this.toDouble());
  }
}

extension TemperatureOps on Temperature {
  Temperature operator +(Temperature other) {
    return Temperature.fromCelsius(
        this.toCelsius + other.toCelsius);
  }

  Temperature operator -(Temperature other) {
    return Temperature.fromCelsius(
        this.toCelsius - other.toCelsius);
  }
}