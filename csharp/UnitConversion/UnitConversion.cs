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

using System;

namespace UnitConversion
{
    public readonly struct Speed : IEquatable<Speed>, IComparable<Speed>
    {
        private readonly double m_ms;
        private const double ConvertKmhMs = 3.6;
        private const double ConvertMphMs = 0.44704;

        private Speed(double ms)
        {
            if (double.IsNaN(ms) || double.IsInfinity(ms) || ms < 0.0)
                throw new ArgumentException("Speed must be a non-negative finite number");
            m_ms = ms;
        }

        public static Speed FromMs(double value) => new Speed(value);
        public static Speed FromKmH(double value) => new Speed(value / ConvertKmhMs);
        public static Speed FromMph(double value) => new Speed(value * ConvertMphMs);

        public double ToMs() => m_ms;
        public double ToKmH() => m_ms * ConvertKmhMs;
        public double ToMph() => m_ms / ConvertMphMs;

        public override string ToString() => $"{ToMs()} m/s";

        public static Speed operator +(Speed a, Speed b) => FromMs(a.m_ms + b.m_ms);
        public static Speed operator -(Speed a, Speed b) => FromMs(a.m_ms - b.m_ms);
        public static Speed operator *(Speed s, double scalar) => FromMs(s.m_ms * scalar);
        public static Speed operator *(double scalar, Speed s) => FromMs(s.m_ms * scalar);

        public static Speed operator /(Speed s, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromMs(s.m_ms / scalar);
        }

        public static Distance operator *(Speed s, Time t) =>
            Distance.FromMeters(s.m_ms * t.ToSeconds());

        public static double operator /(Speed a, Speed b)
        {
            if (b.ToMs() == 0.0) throw new ArgumentException("Speed cannot be zero");
            return a.m_ms / b.m_ms;
        }

        public static Acceleration operator /(Speed s, Time t)
        {
            if (t.ToSeconds() == 0.0) throw new ArgumentException("Time cannot be zero");
            return Acceleration.FromMs2(s.m_ms / t.ToSeconds());
        }

        public static Time operator /(Speed s, Acceleration a)
        {
            if (a.ToMs2() == 0.0) throw new ArgumentException("Acceleration cannot be zero");
            return Time.FromSeconds(s.m_ms / a.ToMs2());
        }

        public bool Equals(Speed other) => m_ms.Equals(other.m_ms);
        public override bool Equals(object? obj) => obj is Speed other && Equals(other);
        public override int GetHashCode() => m_ms.GetHashCode();
        public int CompareTo(Speed other) => m_ms.CompareTo(other.m_ms);

        public static bool operator ==(Speed left, Speed right) => left.Equals(right);
        public static bool operator !=(Speed left, Speed right) => !left.Equals(right);
        public static bool operator <(Speed left, Speed right) => left.CompareTo(right) < 0;
        public static bool operator >(Speed left, Speed right) => left.CompareTo(right) > 0;
        public static bool operator <=(Speed left, Speed right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Speed left, Speed right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Temperature : IEquatable<Temperature>, IComparable<Temperature>
    {
        private readonly double m_celsius;
        private const double AbsoluteZeroC = -273.15;
        private const double FOffset = 32.0;
        private const double FFactor = 1.8;
        private const double KOffset = 273.15;

        private Temperature(double c)
        {
            if (double.IsNaN(c) || double.IsInfinity(c) || c < AbsoluteZeroC)
                throw new ArgumentException("Temperature below absolute zero or invalid");
            m_celsius = c;
        }

        public static Temperature FromCelsius(double v) => new Temperature(v);
        public static Temperature FromFahrenheit(double v) => new Temperature((v - FOffset) / FFactor);
        public static Temperature FromKelvin(double v) => new Temperature(v - KOffset);

        public double ToCelsius() => m_celsius;
        public double ToFahrenheit() => m_celsius * FFactor + FOffset;
        public double ToKelvin() => m_celsius + KOffset;

        public override string ToString() => $"{ToCelsius()} °C";

        public static Temperature operator +(Temperature a, Temperature b) =>
            FromCelsius(a.m_celsius + b.m_celsius);
        public static Temperature operator -(Temperature a, Temperature b) =>
            FromCelsius(a.m_celsius - b.m_celsius);
        public bool Equals(Temperature other) => m_celsius.Equals(other.m_celsius);
        public override bool Equals(object? obj) => obj is Temperature other && Equals(other);
        public override int GetHashCode() => m_celsius.GetHashCode();
        public int CompareTo(Temperature other) => m_celsius.CompareTo(other.m_celsius);

        public static bool operator ==(Temperature left, Temperature right) => left.Equals(right);
        public static bool operator !=(Temperature left, Temperature right) => !left.Equals(right);
        public static bool operator <(Temperature left, Temperature right) => left.CompareTo(right) < 0;
        public static bool operator >(Temperature left, Temperature right) => left.CompareTo(right) > 0;
        public static bool operator <=(Temperature left, Temperature right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Temperature left, Temperature right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Mass : IEquatable<Mass>, IComparable<Mass>
    {
        private readonly double mWeightKg;
        private const double GToKg = 0.001;
        private const double LbToKg = 0.45359237;
        private const double OzToKg = 0.028349523125;

        private Mass(double kg)
        {
            if (double.IsNaN(kg) || double.IsInfinity(kg) || kg < 0.0)
                throw new ArgumentException("Mass must be a non-negative finite number");
            mWeightKg = kg;
        }

        public static Mass FromKg(double v) => new Mass(v);
        public static Mass FromGram(double v) => new Mass(v * GToKg);
        public static Mass FromLb(double v) => new Mass(v * LbToKg);
        public static Mass FromOz(double v) => new Mass(v * OzToKg);

        public double ToKg() => mWeightKg;
        public double ToGram() => mWeightKg / GToKg;
        public double ToLb() => mWeightKg / LbToKg;
        public double ToOz() => mWeightKg / OzToKg;

        public override string ToString() => $"{ToKg()} kg";

        public static Mass operator +(Mass a, Mass b) =>
            FromKg(a.mWeightKg + b.mWeightKg);

        public static Mass operator -(Mass a, Mass b) =>
            FromKg(a.mWeightKg - b.mWeightKg);

        public static Mass operator *(Mass m, double scalar) =>
            FromKg(m.mWeightKg * scalar);

        public static Mass operator *(double scalar, Mass m) =>
            FromKg(m.mWeightKg * scalar);

        public static Mass operator /(Mass m, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromKg(m.mWeightKg / scalar);
        }

        public static double operator /(Mass a, Mass b)
        {
            if (b.ToKg() == 0.0) throw new ArgumentException("Mass cannot be zero");
            return a.mWeightKg / b.mWeightKg;
        }

        public bool Equals(Mass other) => mWeightKg.Equals(other.mWeightKg);
        public override bool Equals(object? obj) => obj is Mass other && Equals(other);
        public override int GetHashCode() => mWeightKg.GetHashCode();
        public int CompareTo(Mass other) => mWeightKg.CompareTo(other.mWeightKg);

        public static bool operator ==(Mass left, Mass right) => left.Equals(right);
        public static bool operator !=(Mass left, Mass right) => !left.Equals(right);
        public static bool operator <(Mass left, Mass right) => left.CompareTo(right) < 0;
        public static bool operator >(Mass left, Mass right) => left.CompareTo(right) > 0;
        public static bool operator <=(Mass left, Mass right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Mass left, Mass right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Distance : IEquatable<Distance>, IComparable<Distance>
    {
        private readonly double m_meters;
        private const double KmToM = 1000.0;
        private const double MileToM = 1609.344;
        private const double FtToM = 0.3048;
        private const double InToM = 0.0254;
        private const double MmToM = 0.001;

        private Distance(double meters)
        {
            if (double.IsNaN(meters) || double.IsInfinity(meters) || meters < 0.0)
                throw new ArgumentException("Distance must be a valid non-negative number");
            m_meters = meters;
        }

        public static Distance FromMeters(double v) => new Distance(v);
        public static Distance FromKm(double v) => new Distance(v * KmToM);
        public static Distance FromMile(double v) => new Distance(v * MileToM);
        public static Distance FromFeet(double v) => new Distance(v * FtToM);
        public static Distance FromInch(double v) => new Distance(v * InToM);
        public static Distance FromMm(double v) => new Distance(v * MmToM);

        public double ToMeters() => m_meters;
        public double ToKm() => m_meters / KmToM;
        public double ToMile() => m_meters / MileToM;
        public double ToFeet() => m_meters / FtToM;
        public double ToInch() => m_meters / InToM;
        public double ToMm() => m_meters / MmToM;

        public override string ToString() => $"{ToMeters()} m";

        public static Distance operator +(Distance a, Distance b) =>
            FromMeters(a.m_meters + b.m_meters);

        public static Distance operator -(Distance a, Distance b) =>
            FromMeters(a.m_meters - b.m_meters);

        public static Distance operator *(Distance d, double scalar) =>
            FromMeters(d.m_meters * scalar);

        public static Distance operator *(double scalar, Distance d) =>
            FromMeters(d.m_meters * scalar);

        public static Distance operator /(Distance d, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromMeters(d.m_meters / scalar);
        }

        public static Speed operator /(Distance d, Time t)
        {
            if (t.ToSeconds() == 0.0) throw new ArgumentException("Time cannot be zero");
            return Speed.FromMs(d.m_meters / t.ToSeconds());
        }

        public static Time operator /(Distance d, Speed s)
        {
            if (s.ToMs() == 0.0) throw new ArgumentException("Speed cannot be zero");
            return Time.FromSeconds(d.m_meters / s.ToMs());
        }

        public static double operator /(Distance a, Distance b)
        {
            if (b.ToMeters() == 0.0) throw new ArgumentException("Distance cannot be zero");
            return a.m_meters / b.m_meters;
        }

        public static Energy operator /(Distance d, EvEfficiency e) =>
            Energy.FromJoules(d.ToKm() / e.ToKmkWh() * 3600000.0);

        public static EvEfficiency operator /(Distance d, Energy e)
        {
            if (e.ToJoules() == 0.0) throw new ArgumentException("Energy cannot be zero");
            return EvEfficiency.FromKmkWh(d.ToKm() / e.ToKwh());
        }

        public bool Equals(Distance other) => m_meters.Equals(other.m_meters);
        public override bool Equals(object? obj) => obj is Distance other && Equals(other);
        public override int GetHashCode() => m_meters.GetHashCode();
        public int CompareTo(Distance other) => m_meters.CompareTo(other.m_meters);

        public static bool operator ==(Distance left, Distance right) => left.Equals(right);
        public static bool operator !=(Distance left, Distance right) => !left.Equals(right);
        public static bool operator <(Distance left, Distance right) => left.CompareTo(right) < 0;
        public static bool operator >(Distance left, Distance right) => left.CompareTo(right) > 0;
        public static bool operator <=(Distance left, Distance right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Distance left, Distance right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Pressure : IEquatable<Pressure>, IComparable<Pressure>
    {
        private readonly double m_kpa;
        private const double BarToKpa = 100.0;
        private const double PsiToKpa = 6.894757293168361;

        private Pressure(double kpa)
        {
            if (double.IsNaN(kpa) || double.IsInfinity(kpa) || kpa < 0.0)
                throw new ArgumentException("Pressure must be a non-negative finite number");
            m_kpa = kpa;
        }

        public static Pressure FromKpa(double v) => new Pressure(v);
        public static Pressure FromBar(double v) => new Pressure(v * BarToKpa);
        public static Pressure FromPsi(double v) => new Pressure(v * PsiToKpa);

        public double ToKpa() => m_kpa;
        public double ToBar() => m_kpa / BarToKpa;
        public double ToPsi() => m_kpa / PsiToKpa;

        public override string ToString() => $"{ToKpa()} kPa";

        public static Pressure operator +(Pressure a, Pressure b) =>
            FromKpa(a.m_kpa + b.m_kpa);

        public static Pressure operator -(Pressure a, Pressure b) =>
            FromKpa(a.m_kpa - b.m_kpa);

        public static Pressure operator *(Pressure p, double scalar) =>
            FromKpa(p.m_kpa * scalar);

        public static Pressure operator *(double scalar, Pressure p) =>
            FromKpa(p.m_kpa * scalar);

        public static Pressure operator /(Pressure p, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromKpa(p.m_kpa / scalar);
        }

        public static double operator /(Pressure a, Pressure b)
        {
            if (b.ToKpa() == 0.0) throw new ArgumentException("Pressure cannot be zero");
            return a.m_kpa / b.m_kpa;
        }

        public bool Equals(Pressure other) => m_kpa.Equals(other.m_kpa);
        public override bool Equals(object? obj) => obj is Pressure other && Equals(other);
        public override int GetHashCode() => m_kpa.GetHashCode();
        public int CompareTo(Pressure other) => m_kpa.CompareTo(other.m_kpa);

        public static bool operator ==(Pressure left, Pressure right) => left.Equals(right);
        public static bool operator !=(Pressure left, Pressure right) => !left.Equals(right);
        public static bool operator <(Pressure left, Pressure right) => left.CompareTo(right) < 0;
        public static bool operator >(Pressure left, Pressure right) => left.CompareTo(right) > 0;
        public static bool operator <=(Pressure left, Pressure right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Pressure left, Pressure right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Power : IEquatable<Power>, IComparable<Power>
    {
        private readonly double m_kw;
        private const double PsToKw = 0.73549875;
        private const double HpToKw = 0.7456998715822702;

        private Power(double kw)
        {
            if (double.IsNaN(kw) || double.IsInfinity(kw) || kw < 0.0)
                throw new ArgumentException("Power must be a valid non-negative number");
            m_kw = kw;
        }

        public static Power FromKw(double v) => new Power(v);
        public static Power FromPs(double v) => new Power(v * PsToKw);
        public static Power FromHp(double v) => new Power(v * HpToKw);

        public double ToKw() => m_kw;
        public double ToPs() => m_kw / PsToKw;
        public double ToHp() => m_kw / HpToKw;

        public override string ToString() => $"{ToKw()} kW";

        public static Power operator +(Power a, Power b) =>
            FromKw(a.m_kw + b.m_kw);

        public static Power operator -(Power a, Power b) =>
            FromKw(a.m_kw - b.m_kw);

        public static Power operator *(Power p, double scalar) =>
            FromKw(p.m_kw * scalar);

        public static Energy operator *(Power p, Time t) =>
            Energy.FromJoules(p.m_kw * 1000.0 * t.ToSeconds());

        public static Power operator *(double scalar, Power p) =>
            FromKw(p.m_kw * scalar);

        public static Power operator /(Power p, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromKw(p.m_kw / scalar);
        }

        public static double operator /(Power a, Power b)
        {
            if (b.ToKw() == 0.0) throw new ArgumentException("Power cannot be zero");
            return a.m_kw / b.m_kw;
        }

        public static Current operator /(Power p, Voltage v)
        {
            if (v.ToVolts() == 0.0) throw new ArgumentException("Voltage cannot be zero");
            return Current.FromAmps(p.m_kw * 1000.0 / v.ToVolts());
        }

        public static Voltage operator /(Power p, Current c)
        {
            if (c.ToAmps() == 0.0) throw new ArgumentException("Current cannot be zero");
            return Voltage.FromVolts(p.m_kw * 1000.0 / c.ToAmps());
        }

        public bool Equals(Power other) => m_kw.Equals(other.m_kw);
        public override bool Equals(object? obj) => obj is Power other && Equals(other);
        public override int GetHashCode() => m_kw.GetHashCode();
        public int CompareTo(Power other) => m_kw.CompareTo(other.m_kw);

        public static bool operator ==(Power left, Power right) => left.Equals(right);
        public static bool operator !=(Power left, Power right) => !left.Equals(right);
        public static bool operator <(Power left, Power right) => left.CompareTo(right) < 0;
        public static bool operator >(Power left, Power right) => left.CompareTo(right) > 0;
        public static bool operator <=(Power left, Power right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Power left, Power right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Torque : IEquatable<Torque>, IComparable<Torque>
    {
        private readonly double m_nm;
        private const double KgfmToNm = 9.80665;
        private const double LbftToNm = 1.3558179483314003;

        private Torque(double nm)
        {
            if (double.IsNaN(nm) || double.IsInfinity(nm) || nm < 0.0)
                throw new ArgumentException("Torque must be a valid non-negative number");
            m_nm = nm;
        }

        public static Torque FromNm(double v) => new Torque(v);
        public static Torque FromKgfm(double v) => new Torque(v * KgfmToNm);
        public static Torque FromLbft(double v) => new Torque(v * LbftToNm);

        public double ToNm() => m_nm;
        public double ToKgfm() => m_nm / KgfmToNm;
        public double ToLbft() => m_nm / LbftToNm;

        public override string ToString() => $"{ToNm()} Nm";

        public static Torque operator +(Torque a, Torque b) =>
            FromNm(a.m_nm + b.m_nm);

        public static Torque operator -(Torque a, Torque b) =>
            FromNm(a.m_nm - b.m_nm);

        public static Torque operator *(Torque t, double scalar) =>
            FromNm(t.m_nm * scalar);

        public static Torque operator *(double scalar, Torque t) =>
            FromNm(t.m_nm * scalar);

        public static Torque operator /(Torque t, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromNm(t.m_nm / scalar);
        }

        public static double operator /(Torque a, Torque b)
        {
            if (b.ToNm() == 0.0) throw new ArgumentException("Torque cannot be zero");
            return a.m_nm / b.m_nm;
        }

        public bool Equals(Torque other) => m_nm.Equals(other.m_nm);
        public override bool Equals(object? obj) => obj is Torque other && Equals(other);
        public override int GetHashCode() => m_nm.GetHashCode();
        public int CompareTo(Torque other) => m_nm.CompareTo(other.m_nm);

        public static bool operator ==(Torque left, Torque right) => left.Equals(right);
        public static bool operator !=(Torque left, Torque right) => !left.Equals(right);
        public static bool operator <(Torque left, Torque right) => left.CompareTo(right) < 0;
        public static bool operator >(Torque left, Torque right) => left.CompareTo(right) > 0;
        public static bool operator <=(Torque left, Torque right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Torque left, Torque right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Angle : IEquatable<Angle>, IComparable<Angle>
    {
        private readonly double m_rad;
        private const double DegToRad = Math.PI / 180.0;
        private const double TwoPi = Math.PI * 2.0;

        private Angle(double rad)
        {
            if (double.IsNaN(rad) || double.IsInfinity(rad))
                throw new ArgumentException("Angle must be finite");
            m_rad = rad;
        }

        public static Angle FromRadians(double v) => new Angle(v);
        public static Angle FromDegrees(double v) => new Angle(v * DegToRad);

        public double ToRadians() => m_rad;
        public double ToDegrees() => m_rad / DegToRad;

        public override string ToString() => $"{ToRadians()} rad";

        public Angle Normalized()
        {
            double normalized = m_rad % TwoPi;
            if (normalized < 0.0)
            {
                normalized += TwoPi;
            }
            return new Angle(normalized);
        }

        public Angle NormalizedSigned()
        {
            double r = (m_rad + Math.PI) % TwoPi;
            if (r < 0.0)
            {
                r += TwoPi;
            }
            return new Angle(r - Math.PI);
        }

        public static Angle operator +(Angle a, Angle b) =>
            FromRadians(a.m_rad + b.m_rad);

        public static Angle operator -(Angle a, Angle b) =>
            FromRadians(a.m_rad - b.m_rad);

        public static Angle operator *(Angle a, double scalar) =>
            FromRadians(a.m_rad * scalar);

        public static Angle operator *(double scalar, Angle a) =>
            FromRadians(a.m_rad * scalar);

        public static Angle operator /(Angle a, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromRadians(a.m_rad / scalar);
        }

        public static double operator /(Angle a, Angle b)
        {
            if (b.ToRadians() == 0.0) throw new ArgumentException("Angle cannot be zero");
            return a.m_rad / b.m_rad;
        }

        public bool Equals(Angle other) => m_rad.Equals(other.m_rad);
        public override bool Equals(object? obj) => obj is Angle other && Equals(other);
        public override int GetHashCode() => m_rad.GetHashCode();
        public int CompareTo(Angle other) => m_rad.CompareTo(other.m_rad);

        public static bool operator ==(Angle left, Angle right) => left.Equals(right);
        public static bool operator !=(Angle left, Angle right) => !left.Equals(right);
        public static bool operator <(Angle left, Angle right) => left.CompareTo(right) < 0;
        public static bool operator >(Angle left, Angle right) => left.CompareTo(right) > 0;
        public static bool operator <=(Angle left, Angle right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Angle left, Angle right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Efficiency : IEquatable<Efficiency>, IComparable<Efficiency>
    {
        private readonly double m_kml;
        private const double MpgToKml = 0.425143707430272;
        private const double MpgImpToKml = 0.3540061899346471;

        private Efficiency(double kml)
        {
            if (double.IsNaN(kml) || double.IsInfinity(kml) || kml <= 0.0)
                throw new ArgumentException("Must be positive");
            m_kml = kml;
        }

        public static Efficiency FromKml(double v) => new Efficiency(v);
        public static Efficiency FromL100km(double v)
        {
            if (double.IsNaN(v) || double.IsInfinity(v) || v <= 0.0)
                throw new ArgumentException("L/100km must be finite and positive");
            return new Efficiency(100.0 / v);
        }
        public static Efficiency FromMpg(double v) => new Efficiency(v * MpgToKml);
        public static Efficiency FromMpgUs(double v) => FromMpg(v);
        public static Efficiency FromMpgImp(double v) => new Efficiency(v * MpgImpToKml);

        public double ToKml() => m_kml;
        public double ToL100km() => 100.0 / m_kml;
        public double ToMpg() => m_kml / MpgToKml;
        public double ToMpgUs() => ToMpg();
        public double ToMpgImp() => m_kml / MpgImpToKml;

        public override string ToString() => $"{ToKml()} km/L";

        public static Efficiency operator *(Efficiency e, double scalar) =>
            FromKml(e.m_kml * scalar);

        public static Efficiency operator *(double scalar, Efficiency e) =>
            FromKml(e.m_kml * scalar);

        public static Efficiency operator /(Efficiency e, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromKml(e.m_kml / scalar);
        }

        public static double operator /(Efficiency a, Efficiency b)
        {
            if (b.ToKml() == 0.0) throw new ArgumentException("Efficiency cannot be zero");
            return a.m_kml / b.m_kml;
        }

        public bool Equals(Efficiency other) => m_kml.Equals(other.m_kml);
        public override bool Equals(object? obj) => obj is Efficiency other && Equals(other);
        public override int GetHashCode() => m_kml.GetHashCode();
        public int CompareTo(Efficiency other) => m_kml.CompareTo(other.m_kml);

        public static bool operator ==(Efficiency left, Efficiency right) => left.Equals(right);
        public static bool operator !=(Efficiency left, Efficiency right) => !left.Equals(right);
        public static bool operator <(Efficiency left, Efficiency right) => left.CompareTo(right) < 0;
        public static bool operator >(Efficiency left, Efficiency right) => left.CompareTo(right) > 0;
        public static bool operator <=(Efficiency left, Efficiency right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Efficiency left, Efficiency right) => left.CompareTo(right) >= 0;
    }

    public readonly struct EvEfficiency : IEquatable<EvEfficiency>, IComparable<EvEfficiency>
    {
        private readonly double m_km_per_kwh;
        private const double MileToKm = 1.609344;

        private EvEfficiency(double kmPerKwh)
        {
            if (double.IsNaN(kmPerKwh) || double.IsInfinity(kmPerKwh) || kmPerKwh <= 0.0)
                throw new ArgumentException("Must be positive");
            m_km_per_kwh = kmPerKwh;
        }

        public static EvEfficiency FromKmkWh(double v) => new EvEfficiency(v);
        public static EvEfficiency FromWhkm(double v)
        {
            if (double.IsNaN(v) || double.IsInfinity(v) || v <= 0.0)
                throw new ArgumentException("Wh/km must be finite and positive");
            return new EvEfficiency(1000.0 / v);
        }
        public static EvEfficiency FromKwh100km(double v)
        {
            if (double.IsNaN(v) || double.IsInfinity(v) || v <= 0.0)
                throw new ArgumentException("kWh/100km must be finite and positive");
            return new EvEfficiency(100.0 / v);
        }
        public static EvEfficiency FromMpKwh(double v) => new EvEfficiency(v * MileToKm);

        public double ToKmkWh() => m_km_per_kwh;
        public double ToWhkm() => 1000.0 / m_km_per_kwh;
        public double ToKwh100km() => 100.0 / m_km_per_kwh;
        public double ToMpKwh() => m_km_per_kwh / MileToKm;

        public override string ToString() => $"{ToKmkWh()} km/kWh";

        public static EvEfficiency operator *(EvEfficiency e, double scalar) =>
            FromKmkWh(e.m_km_per_kwh * scalar);

        public static Distance operator *(EvEfficiency e, Energy energy) =>
            Distance.FromMeters(energy.ToKwh() * e.m_km_per_kwh * 1000.0);

        public static EvEfficiency operator *(double scalar, EvEfficiency e) =>
            FromKmkWh(e.m_km_per_kwh * scalar);

        public static EvEfficiency operator /(EvEfficiency e, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromKmkWh(e.m_km_per_kwh / scalar);
        }

        public static double operator /(EvEfficiency a, EvEfficiency b)
        {
            if (b.ToKmkWh() == 0.0) throw new ArgumentException("EvEfficiency cannot be zero");
            return a.m_km_per_kwh / b.m_km_per_kwh;
        }

        public bool Equals(EvEfficiency other) => m_km_per_kwh.Equals(other.m_km_per_kwh);
        public override bool Equals(object? obj) => obj is EvEfficiency other && Equals(other);
        public override int GetHashCode() => m_km_per_kwh.GetHashCode();
        public int CompareTo(EvEfficiency other) => m_km_per_kwh.CompareTo(other.m_km_per_kwh);

        public static bool operator ==(EvEfficiency left, EvEfficiency right) => left.Equals(right);
        public static bool operator !=(EvEfficiency left, EvEfficiency right) => !left.Equals(right);
        public static bool operator <(EvEfficiency left, EvEfficiency right) => left.CompareTo(right) < 0;
        public static bool operator >(EvEfficiency left, EvEfficiency right) => left.CompareTo(right) > 0;
        public static bool operator <=(EvEfficiency left, EvEfficiency right) => left.CompareTo(right) <= 0;
        public static bool operator >=(EvEfficiency left, EvEfficiency right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Energy : IEquatable<Energy>, IComparable<Energy>
    {
        private readonly double m_joules;
        private const double WhToJoules = 3600.0;
        private const double KwhToJoules = 3600000.0;

        private Energy(double joules)
        {
            if (double.IsNaN(joules) || double.IsInfinity(joules) || joules < 0.0)
                throw new ArgumentException("Energy must be a valid non-negative number");
            m_joules = joules;
        }

        public static Energy FromJoules(double v) => new Energy(v);
        public static Energy FromWh(double v) => new Energy(v * WhToJoules);
        public static Energy FromKwh(double v) => new Energy(v * KwhToJoules);

        public double ToJoules() => m_joules;
        public double ToWh() => m_joules / WhToJoules;
        public double ToKwh() => m_joules / KwhToJoules;

        public override string ToString() => $"{ToJoules()} J";

        public static Energy operator +(Energy a, Energy b) =>
            FromJoules(a.m_joules + b.m_joules);

        public static Energy operator -(Energy a, Energy b) =>
            FromJoules(a.m_joules - b.m_joules);

        public static Energy operator *(Energy e, double scalar) =>
            FromJoules(e.m_joules * scalar);

        public static Energy operator *(double scalar, Energy e) =>
            FromJoules(e.m_joules * scalar);

        public static Energy operator /(Energy e, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromJoules(e.m_joules / scalar);
        }

        public static double operator /(Energy a, Energy b)
        {
            if (b.ToJoules() == 0.0) throw new ArgumentException("Energy cannot be zero");
            return a.m_joules / b.m_joules;
        }

        public static Distance operator *(Energy e, EvEfficiency ev) =>
            Distance.FromMeters(e.ToKwh() * ev.ToKmkWh() * 1000.0);

        public static Time operator /(Energy e, Power p)
        {
            if (p.ToKw() == 0.0) throw new ArgumentException("Power cannot be zero");
            return Time.FromSeconds(e.m_joules / (p.ToKw() * 1000.0));
        }

        public static Power operator /(Energy e, Time t)
        {
            if (t.ToSeconds() == 0.0) throw new ArgumentException("Time cannot be zero");
            return Power.FromKw(e.m_joules / t.ToSeconds() / 1000.0);
        }

        public bool Equals(Energy other) => m_joules.Equals(other.m_joules);
        public override bool Equals(object? obj) => obj is Energy other && Equals(other);
        public override int GetHashCode() => m_joules.GetHashCode();
        public int CompareTo(Energy other) => m_joules.CompareTo(other.m_joules);

        public static bool operator ==(Energy left, Energy right) => left.Equals(right);
        public static bool operator !=(Energy left, Energy right) => !left.Equals(right);
        public static bool operator <(Energy left, Energy right) => left.CompareTo(right) < 0;
        public static bool operator >(Energy left, Energy right) => left.CompareTo(right) > 0;
        public static bool operator <=(Energy left, Energy right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Energy left, Energy right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Voltage : IEquatable<Voltage>, IComparable<Voltage>
    {
        private readonly double m_volts;
        private const double MvToVolts = 0.001;
        private const double KvToVolts = 1000.0;

        private Voltage(double volts)
        {
            if (double.IsNaN(volts) || double.IsInfinity(volts) || volts < 0.0)
                throw new ArgumentException("Voltage must be a valid non-negative number");
            m_volts = volts;
        }

        public static Voltage FromVolts(double v) => new Voltage(v);
        public static Voltage FromMillivolts(double v) => new Voltage(v * MvToVolts);
        public static Voltage FromKilovolts(double v) => new Voltage(v * KvToVolts);

        public double ToVolts() => m_volts;
        public double ToMillivolts() => m_volts / MvToVolts;
        public double ToKilovolts() => m_volts / KvToVolts;

        public override string ToString() => $"{ToVolts()} V";

        public static Voltage operator +(Voltage a, Voltage b) =>
            FromVolts(a.m_volts + b.m_volts);

        public static Voltage operator -(Voltage a, Voltage b) =>
            FromVolts(a.m_volts - b.m_volts);

        public static Voltage operator *(Voltage v, double scalar) =>
            FromVolts(v.m_volts * scalar);

        public static Voltage operator *(double scalar, Voltage v) =>
            FromVolts(v.m_volts * scalar);

        public static Voltage operator /(Voltage v, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromVolts(v.m_volts / scalar);
        }

        public static double operator /(Voltage a, Voltage b)
        {
            if (b.ToVolts() == 0.0) throw new ArgumentException("Voltage cannot be zero");
            return a.m_volts / b.m_volts;
        }

        public static Power operator *(Voltage v, Current c) =>
            Power.FromKw(v.m_volts * c.ToAmps() / 1000.0);

        public bool Equals(Voltage other) => m_volts.Equals(other.m_volts);
        public override bool Equals(object? obj) => obj is Voltage other && Equals(other);
        public override int GetHashCode() => m_volts.GetHashCode();
        public int CompareTo(Voltage other) => m_volts.CompareTo(other.m_volts);

        public static bool operator ==(Voltage left, Voltage right) => left.Equals(right);
        public static bool operator !=(Voltage left, Voltage right) => !left.Equals(right);
        public static bool operator <(Voltage left, Voltage right) => left.CompareTo(right) < 0;
        public static bool operator >(Voltage left, Voltage right) => left.CompareTo(right) > 0;
        public static bool operator <=(Voltage left, Voltage right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Voltage left, Voltage right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Current : IEquatable<Current>, IComparable<Current>
    {
        private readonly double m_amps;
        private const double MaToAmps = 0.001;

        private Current(double amps)
        {
            if (double.IsNaN(amps) || double.IsInfinity(amps))
                throw new ArgumentException("Current must be a valid finite number");
            m_amps = amps;
        }

        public static Current FromAmps(double v) => new Current(v);
        public static Current FromMilliamps(double v) => new Current(v * MaToAmps);

        public double ToAmps() => m_amps;
        public double ToMilliamps() => m_amps / MaToAmps;

        public override string ToString() => $"{ToAmps()} A";

        public static Current operator +(Current a, Current b) =>
            FromAmps(a.m_amps + b.m_amps);

        public static Current operator -(Current a, Current b) =>
            FromAmps(a.m_amps - b.m_amps);

        public static Current operator *(Current c, double scalar) =>
            FromAmps(c.m_amps * scalar);

        public static Current operator *(double scalar, Current c) =>
            FromAmps(c.m_amps * scalar);

        public static Current operator /(Current c, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromAmps(c.m_amps / scalar);
        }

        public static double operator /(Current a, Current b)
        {
            if (b.ToAmps() == 0.0) throw new ArgumentException("Current cannot be zero");
            return a.m_amps / b.m_amps;
        }

        public static Power operator *(Current c, Voltage v) =>
            Power.FromKw(v.ToVolts() * c.m_amps / 1000.0);

        public bool Equals(Current other) => m_amps.Equals(other.m_amps);
        public override bool Equals(object? obj) => obj is Current other && Equals(other);
        public override int GetHashCode() => m_amps.GetHashCode();
        public int CompareTo(Current other) => m_amps.CompareTo(other.m_amps);

        public static bool operator ==(Current left, Current right) => left.Equals(right);
        public static bool operator !=(Current left, Current right) => !left.Equals(right);
        public static bool operator <(Current left, Current right) => left.CompareTo(right) < 0;
        public static bool operator >(Current left, Current right) => left.CompareTo(right) > 0;
        public static bool operator <=(Current left, Current right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Current left, Current right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Volume : IEquatable<Volume>, IComparable<Volume>
    {
        private readonly double m_liters;
        private const double UsGalToL = 3.785411784;
        private const double ImpGalToL = 4.54609;

        private Volume(double l)
        {
            if (double.IsNaN(l) || double.IsInfinity(l) || l < 0.0)
                throw new ArgumentException("Volume must be a non-negative finite number");
            m_liters = l;
        }

        public static Volume FromLiters(double v) => new Volume(v);
        public static Volume FromMl(double v) => new Volume(v / 1000.0);
        public static Volume FromUsGallons(double v) => new Volume(v * UsGalToL);
        public static Volume FromImpGallons(double v) => new Volume(v * ImpGalToL);

        public double ToLiters() => m_liters;
        public double ToMl() => m_liters * 1000.0;
        public double ToUsGallons() => m_liters / UsGalToL;
        public double ToImpGallons() => m_liters / ImpGalToL;

        public override string ToString() => $"{ToLiters()} L";

        public static Volume operator +(Volume a, Volume b) =>
            FromLiters(a.m_liters + b.m_liters);

        public static Volume operator -(Volume a, Volume b) =>
            FromLiters(a.m_liters - b.m_liters);

        public static Volume operator *(Volume v, double scalar) =>
            FromLiters(v.m_liters * scalar);

        public static Volume operator *(double scalar, Volume v) =>
            FromLiters(v.m_liters * scalar);

        public static Volume operator /(Volume v, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromLiters(v.m_liters / scalar);
        }

        public static double operator /(Volume a, Volume b)
        {
            if (b.ToLiters() == 0.0) throw new ArgumentException("Volume cannot be zero");
            return a.m_liters / b.m_liters;
        }

        public bool Equals(Volume other) => m_liters.Equals(other.m_liters);
        public override bool Equals(object? obj) => obj is Volume other && Equals(other);
        public override int GetHashCode() => m_liters.GetHashCode();
        public int CompareTo(Volume other) => m_liters.CompareTo(other.m_liters);

        public static bool operator ==(Volume left, Volume right) => left.Equals(right);
        public static bool operator !=(Volume left, Volume right) => !left.Equals(right);
        public static bool operator <(Volume left, Volume right) => left.CompareTo(right) < 0;
        public static bool operator >(Volume left, Volume right) => left.CompareTo(right) > 0;
        public static bool operator <=(Volume left, Volume right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Volume left, Volume right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Time : IEquatable<Time>, IComparable<Time>
    {
        private readonly double m_sec;

        private Time(double s)
        {
            if (double.IsNaN(s) || double.IsInfinity(s) || s < 0.0)
                throw new ArgumentException("Invalid Time");
            m_sec = s;
        }

        public static Time FromSeconds(double v) => new Time(v);
        public static Time FromMinutes(double v) => new Time(v * 60.0);
        public static Time FromHours(double v) => new Time(v * 3600.0);

        public double ToSeconds() => m_sec;
        public double ToMinutes() => m_sec / 60.0;
        public double ToHours() => m_sec / 3600.0;

        public override string ToString() => $"{ToSeconds()} s";

        public static Time operator +(Time a, Time b) =>
            FromSeconds(a.m_sec + b.m_sec);

        public static Time operator -(Time a, Time b) =>
            FromSeconds(a.m_sec - b.m_sec);

        public static Time operator *(Time t, double scalar) =>
            FromSeconds(t.m_sec * scalar);

        public static Time operator *(double scalar, Time t) =>
            FromSeconds(t.m_sec * scalar);

        public static Energy operator *(Time t, Power p) =>
            Energy.FromJoules(p.ToKw() * 1000.0 * t.ToSeconds());

        public static Distance operator *(Time t, Speed s) =>
            Distance.FromMeters(t.m_sec * s.ToMs());

        public static Time operator /(Time t, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromSeconds(t.m_sec / scalar);
        }

        public static double operator /(Time a, Time b)
        {
            if (b.ToSeconds() == 0.0) throw new ArgumentException("Time cannot be zero");
            return a.m_sec / b.m_sec;
        }

        public bool Equals(Time other) => m_sec.Equals(other.m_sec);
        public override bool Equals(object? obj) => obj is Time other && Equals(other);
        public override int GetHashCode() => m_sec.GetHashCode();
        public int CompareTo(Time other) => m_sec.CompareTo(other.m_sec);

        public static bool operator ==(Time left, Time right) => left.Equals(right);
        public static bool operator !=(Time left, Time right) => !left.Equals(right);
        public static bool operator <(Time left, Time right) => left.CompareTo(right) < 0;
        public static bool operator >(Time left, Time right) => left.CompareTo(right) > 0;
        public static bool operator <=(Time left, Time right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Time left, Time right) => left.CompareTo(right) >= 0;
    }

    public readonly struct Acceleration : IEquatable<Acceleration>, IComparable<Acceleration>
    {
        private readonly double m_a;

        private Acceleration(double a)
        {
            if (double.IsNaN(a) || double.IsInfinity(a))
                throw new ArgumentException("Invalid Accel");
            m_a = a;
        }

        public static Acceleration FromMs2(double a) => new Acceleration(a);
        public static Acceleration FromSpeedAndTime(Speed s, Time t) =>
            new Acceleration(s.ToMs() / t.ToSeconds());

        public double ToMs2() => m_a;

        public override string ToString() => $"{ToMs2()} m/s^2";

        public static Acceleration operator +(Acceleration a, Acceleration b) =>
            FromMs2(a.m_a + b.m_a);

        public static Acceleration operator -(Acceleration a, Acceleration b) =>
            FromMs2(a.m_a - b.m_a);

        public static Acceleration operator *(Acceleration a, double scalar) =>
            FromMs2(a.m_a * scalar);

        public static Acceleration operator *(double scalar, Acceleration a) =>
            FromMs2(a.m_a * scalar);

        public static Acceleration operator /(Acceleration a, double scalar)
        {
            if (scalar == 0.0) throw new ArgumentException("Scalar cannot be zero");
            return FromMs2(a.m_a / scalar);
        }

        public static Speed operator *(Acceleration a, Time t) =>
            Speed.FromMs(a.m_a * t.ToSeconds());

        public static Speed operator /(Time t, Acceleration a)
        {
            if (a.ToMs2() == 0.0) throw new ArgumentException("Acceleration cannot be zero");
            return Speed.FromMs(t.ToSeconds() / a.ToMs2());
        }

        public static Acceleration operator /(Acceleration acc, Time t)
        {
            if (t.ToSeconds() == 0.0) throw new ArgumentException("Time cannot be zero");
            return FromMs2(acc.ToMs2() / t.ToSeconds());
        }

        public static double operator /(Acceleration a, Acceleration b)
        {
            if (b.ToMs2() == 0.0) throw new ArgumentException("Acceleration cannot be zero");
            return a.m_a / b.m_a;
        }

        public bool Equals(Acceleration other) => m_a.Equals(other.m_a);
        public override bool Equals(object? obj) => obj is Acceleration other && Equals(other);
        public override int GetHashCode() => m_a.GetHashCode();
        public int CompareTo(Acceleration other) => m_a.CompareTo(other.m_a);

        public static bool operator ==(Acceleration left, Acceleration right) => left.Equals(right);
        public static bool operator !=(Acceleration left, Acceleration right) => !left.Equals(right);
        public static bool operator <(Acceleration left, Acceleration right) => left.CompareTo(right) < 0;
        public static bool operator >(Acceleration left, Acceleration right) => left.CompareTo(right) > 0;
        public static bool operator <=(Acceleration left, Acceleration right) => left.CompareTo(right) <= 0;
        public static bool operator >=(Acceleration left, Acceleration right) => left.CompareTo(right) >= 0;
    }
}