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

#ifndef UNIT_CONVERSION_HPP
#define UNIT_CONVERSION_HPP

#define UNIT_CONVERSION_VERSION "1.0.0"

#include <cmath>
#include <stdexcept>
#include <limits>
#include <ostream>



class Speed {
private:
    double m_ms; // internal value is based on m/s
    explicit Speed(double ms) : m_ms(ms) {
        if (!std::isfinite(ms)) {
            throw std::invalid_argument("Speed must be finite");
        }        
        if (ms<0.0) {
            throw std::invalid_argument("Speed must be non-negative");
        }        
    }
    static constexpr double convert_kmh_ms = 3.6;
    static constexpr double convert_mph_ms = 0.44704;

public:
    static Speed fromKmH(double value) { return Speed(value / convert_kmh_ms); }
    static Speed fromMph(double value) { return Speed(value * convert_mph_ms); }
    static Speed fromMs(double value) { return Speed(value); }

    constexpr double toKmH() const noexcept { return m_ms * convert_kmh_ms; }
    constexpr double toMph() const noexcept { return m_ms / convert_mph_ms; }
    constexpr double toMs() const noexcept { return m_ms; }

    bool operator==(const Speed& other) const noexcept { return m_ms == other.m_ms; }
    bool operator!=(const Speed& other) const noexcept { return m_ms != other.m_ms; }
    bool operator<(const Speed& other) const noexcept { return m_ms < other.m_ms; }
    bool operator<=(const Speed& other) const noexcept { return m_ms <= other.m_ms; }
    bool operator>(const Speed& other) const noexcept { return m_ms > other.m_ms; }
    bool operator>=(const Speed& other) const noexcept { return m_ms >= other.m_ms; }

    friend std::ostream& operator<<(std::ostream& os, const Speed& s) {
        return os << s.m_ms << " m/s";
    }
};


class Temperature {
private:
    double m_celsius;
    static constexpr double ABSOLUTE_ZERO_C = -273.15;
    static constexpr double F_OFFSET = 32.0;
    static constexpr double F_FACTOR = 1.8;
    static constexpr double K_OFFSET = 273.15;

    explicit Temperature(double c) : m_celsius(c) {
        if (!std::isfinite(c) || c < ABSOLUTE_ZERO_C) {
            throw std::invalid_argument("Temperature must be finite and above absolute zero");
        }
    }

public:
    static Temperature fromCelsius(double v) { return Temperature(v); }
    static Temperature fromFahrenheit(double v) { return Temperature((v - F_OFFSET) / F_FACTOR); }
    static Temperature fromKelvin(double v) { return Temperature(v - K_OFFSET); }

    constexpr double toCelsius() const noexcept { return m_celsius; }
    constexpr double toFahrenheit() const noexcept { return m_celsius * F_FACTOR + F_OFFSET; }
    constexpr double toKelvin() const noexcept { return m_celsius + K_OFFSET; }

    Temperature operator+(const Temperature& deltaC) const { return Temperature(m_celsius + deltaC.toCelsius()); }
    Temperature operator-(const Temperature& deltaC) const { return Temperature(m_celsius - deltaC.toCelsius()); }

    bool operator==(const Temperature& other) const noexcept { return m_celsius == other.m_celsius; }
    bool operator!=(const Temperature& other) const noexcept { return m_celsius != other.m_celsius; }
    bool operator<(const Temperature& other) const noexcept { return m_celsius < other.m_celsius; }
    bool operator<=(const Temperature& other) const noexcept { return m_celsius <= other.m_celsius; }
    bool operator>(const Temperature& other) const noexcept { return m_celsius > other.m_celsius; }
    bool operator>=(const Temperature& other) const noexcept { return m_celsius >= other.m_celsius; }

    friend std::ostream& operator<<(std::ostream& os, const Temperature& t) {
        return os << t.m_celsius << " °C";
    }
};


class Mass {
private:
    double mWeightKg;
    static constexpr double G_TO_KG = 0.001;
    static constexpr double LB_TO_KG = 0.45359237;
    static constexpr double OZ_TO_KG = 0.028349523125;

    explicit Mass(double kg) : mWeightKg(kg) {
        if (!std::isfinite(kg)) {
            throw std::invalid_argument("Mass must be finite");
        }
        if (kg < 0.0) {
            throw std::invalid_argument("Mass must be non-negative");
        }
    }

public:
    static Mass fromKg(double v) { return Mass(v); }
    static Mass fromGram(double v) { return Mass(v * G_TO_KG); }
    static Mass fromLb(double v) { return Mass(v * LB_TO_KG); }
    static Mass fromOz(double v) { return Mass(v * OZ_TO_KG); }

    constexpr double toKg() const noexcept { return mWeightKg; }
    constexpr double toGram() const noexcept { return mWeightKg / G_TO_KG; }
    constexpr double toLb() const noexcept { return mWeightKg / LB_TO_KG; }
    constexpr double toOz() const noexcept { return mWeightKg / OZ_TO_KG; }

    bool operator==(const Mass& other) const noexcept { return mWeightKg == other.mWeightKg; }
    bool operator!=(const Mass& other) const noexcept { return mWeightKg != other.mWeightKg; }
    bool operator<(const Mass& other) const noexcept { return mWeightKg < other.mWeightKg; }
    bool operator<=(const Mass& other) const noexcept { return mWeightKg <= other.mWeightKg; }
    bool operator>(const Mass& other) const noexcept { return mWeightKg > other.mWeightKg; }
    bool operator>=(const Mass& other) const noexcept { return mWeightKg >= other.mWeightKg; }

    friend std::ostream& operator<<(std::ostream& os, const Mass& m) {
        return os << m.mWeightKg << " kg";
    }
};


class Distance {
private:
    double m_meters;
    static constexpr double KM_TO_M = 1000.0;
    static constexpr double MILE_TO_M = 1609.344;
    static constexpr double FT_TO_M = 0.3048;
    static constexpr double IN_TO_M = 0.0254;
    static constexpr double MM_TO_M = 0.001;

    explicit Distance(double meters) : m_meters(meters) {
        if (!std::isfinite(meters)) {
            throw std::invalid_argument("Distance must be finite");
        }
        if (meters < 0.0) {
            throw std::invalid_argument("Distance must be non-negative");
        }        
    }

public:
    static Distance fromMeters(double v) { return Distance(v); }
    static Distance fromKm(double v) { return Distance(v * KM_TO_M); }
    static Distance fromMile(double v) { return Distance(v * MILE_TO_M); }
    static Distance fromFeet(double v) { return Distance(v * FT_TO_M); }
    static Distance fromInch(double v) { return Distance(v * IN_TO_M); }
    static Distance fromMm(double v) { return Distance(v * MM_TO_M); }

    constexpr double toMeters() const noexcept { return m_meters; }
    constexpr double toKm() const noexcept { return m_meters / KM_TO_M; }
    constexpr double toMile() const noexcept { return m_meters / MILE_TO_M; }
    constexpr double toFeet() const noexcept { return m_meters / FT_TO_M; }
    constexpr double toInch() const noexcept { return m_meters / IN_TO_M; }
    constexpr double toMm() const noexcept { return m_meters / MM_TO_M; }

    bool operator==(const Distance& other) const noexcept { return m_meters == other.m_meters; }
    bool operator!=(const Distance& other) const noexcept { return m_meters != other.m_meters; }
    bool operator<(const Distance& other) const noexcept { return m_meters < other.m_meters; }
    bool operator<=(const Distance& other) const noexcept { return m_meters <= other.m_meters; }
    bool operator>(const Distance& other) const noexcept { return m_meters > other.m_meters; }
    bool operator>=(const Distance& other) const noexcept { return m_meters >= other.m_meters; }

    friend std::ostream& operator<<(std::ostream& os, const Distance& d) {
        return os << d.m_meters << " m";
    }
};


class Pressure {
private:
    double m_kpa;
    static constexpr double BAR_TO_KPA = 100.0;
    static constexpr double PSI_TO_KPA = 6.894757293168361;

    explicit Pressure(double kpa) : m_kpa(kpa) {
        if (!std::isfinite(kpa)) {
            throw std::invalid_argument("Pressure must be finite");
        }
        if (kpa < 0.0) {
            throw std::invalid_argument("Pressure must be non-negative");
        }
    }

public:
    static Pressure fromKpa(double v) { return Pressure(v); }
    static Pressure fromBar(double v) { return Pressure(v * BAR_TO_KPA); }
    static Pressure fromPsi(double v) { return Pressure(v * PSI_TO_KPA); }

    constexpr double toKpa() const noexcept { return m_kpa; }
    constexpr double toBar() const noexcept { return m_kpa / BAR_TO_KPA; }
    constexpr double toPsi() const noexcept { return m_kpa / PSI_TO_KPA; }

    bool operator==(const Pressure& other) const noexcept { return m_kpa == other.m_kpa; }
    bool operator!=(const Pressure& other) const noexcept { return m_kpa != other.m_kpa; }
    bool operator<(const Pressure& other) const noexcept { return m_kpa < other.m_kpa; }
    bool operator<=(const Pressure& other) const noexcept { return m_kpa <= other.m_kpa; }
    bool operator>(const Pressure& other) const noexcept { return m_kpa > other.m_kpa; }
    bool operator>=(const Pressure& other) const noexcept { return m_kpa >= other.m_kpa; }

    friend std::ostream& operator<<(std::ostream& os, const Pressure& p) {
        return os << p.m_kpa << " kPa";
    }
};


class Power {
private:
    double m_kw;
    static constexpr double PS_TO_KW = 0.73549875;
    static constexpr double HP_TO_KW = 0.7456998715822702;

    explicit Power(double kw) : m_kw(kw) {
        if (!std::isfinite(kw)) {
            throw std::invalid_argument("Power must be finite");
        }
        if (kw < 0.0) {
            throw std::invalid_argument("Power must be non-negative");
        }        
    }

public:
    static Power fromKw(double v) { return Power(v); }
    static Power fromPs(double v) { return Power(v * PS_TO_KW); }
    static Power fromHp(double v) { return Power(v * HP_TO_KW); }

    constexpr double toKw() const noexcept { return m_kw; }
    constexpr double toPs() const noexcept { return m_kw / PS_TO_KW; }
    constexpr double toHp() const noexcept { return m_kw / HP_TO_KW; }

    bool operator==(const Power& other) const noexcept { return m_kw == other.m_kw; }
    bool operator!=(const Power& other) const noexcept { return m_kw != other.m_kw; }
    bool operator<(const Power& other) const noexcept { return m_kw < other.m_kw; }
    bool operator<=(const Power& other) const noexcept { return m_kw <= other.m_kw; }
    bool operator>(const Power& other) const noexcept { return m_kw > other.m_kw; }
    bool operator>=(const Power& other) const noexcept { return m_kw >= other.m_kw; }

    friend std::ostream& operator<<(std::ostream& os, const Power& pow) {
        return os << pow.m_kw << " kW";
    }
};


class Torque {
private:
    double m_nm;
    static constexpr double KGFM_TO_NM = 9.80665;
    static constexpr double LBFT_TO_NM = 1.3558179483314003;

    explicit Torque(double nm) : m_nm(nm) {
        if (!std::isfinite(nm)){
            throw std::invalid_argument("Torque must be finite");
        }
        if (nm < 0.0) {
            throw std::invalid_argument("Torque must be non-negative");
        }        
    }

public:
    static Torque fromNm(double v) { return Torque(v); }
    static Torque fromKgfm(double v) { return Torque(v * KGFM_TO_NM); }
    static Torque fromLbft(double v) { return Torque(v * LBFT_TO_NM); }

    constexpr double toNm() const noexcept { return m_nm; }
    constexpr double toKgfm() const noexcept { return m_nm / KGFM_TO_NM; }
    constexpr double toLbft() const noexcept { return m_nm / LBFT_TO_NM; }

    bool operator==(const Torque& other) const noexcept { return m_nm == other.m_nm; }
    bool operator!=(const Torque& other) const noexcept { return m_nm != other.m_nm; }
    bool operator<(const Torque& other) const noexcept { return m_nm < other.m_nm; }
    bool operator<=(const Torque& other) const noexcept { return m_nm <= other.m_nm; }
    bool operator>(const Torque& other) const noexcept { return m_nm > other.m_nm; }
    bool operator>=(const Torque& other) const noexcept { return m_nm >= other.m_nm; }

    friend std::ostream& operator<<(std::ostream& os, const Torque& t) {
        return os << t.m_nm << " Nm";
    }
};


class Angle {
private:
    double m_rad;
    static constexpr double DEG_TO_RAD = 3.14159265358979323846 / 180.0;

    explicit Angle(double rad) : m_rad(rad) {
        if (!std::isfinite(rad)) {
            throw std::invalid_argument("Angle must be finite");
        }
    }

public:
    static Angle fromRadians(double v) { return Angle(v); }
    static Angle fromDegrees(double v) { return Angle(v * DEG_TO_RAD); }

    constexpr double toRadians() const noexcept { return m_rad; }
    constexpr double toDegrees() const noexcept { return m_rad / DEG_TO_RAD; }

    Angle normalized() const {
        double r = std::fmod(m_rad, 2.0 * 3.14159265358979323846);
        if (r < 0.0) {
            r += 2.0 * 3.14159265358979323846;
        }
        return Angle(r);
    }

    Angle normalizedSigned() const {
        double r = std::fmod(m_rad + 3.14159265358979323846, 2.0 * 3.14159265358979323846);
        if (r < 0.0) {
            r += 2.0 * 3.14159265358979323846;
        }
        return Angle(r - 3.14159265358979323846);
    }

    bool operator==(const Angle& other) const noexcept { return m_rad == other.m_rad; }
    bool operator!=(const Angle& other) const noexcept { return m_rad != other.m_rad; }
    bool operator<(const Angle& other) const noexcept { return m_rad < other.m_rad; }
    bool operator<=(const Angle& other) const noexcept { return m_rad <= other.m_rad; }
    bool operator>(const Angle& other) const noexcept { return m_rad > other.m_rad; }
    bool operator>=(const Angle& other) const noexcept { return m_rad >= other.m_rad; }

    friend std::ostream& operator<<(std::ostream& os, const Angle& a) {
        return os << a.m_rad << " rad";
    }
};


class Efficiency {
private:
    double m_kml;
    static constexpr double MPG_TO_KML = 0.425143707430272;
    static constexpr double MPG_IMP_TO_KML = 0.3540061899346471;

    explicit Efficiency(double kml) : m_kml(kml) {
        if( !std::isfinite(kml) || m_kml <= 0.0 ){
            throw std::invalid_argument("Efficiency must be positive");
        }
    }

public:
    static Efficiency fromKml(double v) { return Efficiency(v); }
    static Efficiency fromL100km(double v) {
        if (!std::isfinite(v) || v <= 0.0) {
            throw std::invalid_argument("L/100km must be finite and positive");
        }
        return Efficiency(100.0 / v);
    }
    static Efficiency fromMpg(double v) { return Efficiency(v * MPG_TO_KML); }
    static Efficiency fromMpgUs(double v) { return fromMpg(v); }
    static Efficiency fromMpgImp(double v) { return Efficiency(v * MPG_IMP_TO_KML); }

    constexpr double toKml() const noexcept { return m_kml; }
    constexpr double toL100km() const noexcept { return 100.0 / m_kml; }
    constexpr double toMpg() const noexcept { return m_kml / MPG_TO_KML; }
    constexpr double toMpgUs() const noexcept { return toMpg(); }
    constexpr double toMpgImp() const noexcept { return m_kml / MPG_IMP_TO_KML; }

    bool operator==(const Efficiency& other) const noexcept { return m_kml == other.m_kml; }
    bool operator!=(const Efficiency& other) const noexcept { return m_kml != other.m_kml; }
    bool operator<(const Efficiency& other) const noexcept { return m_kml < other.m_kml; }
    bool operator<=(const Efficiency& other) const noexcept { return m_kml <= other.m_kml; }
    bool operator>(const Efficiency& other) const noexcept { return m_kml > other.m_kml; }
    bool operator>=(const Efficiency& other) const noexcept { return m_kml >= other.m_kml; }

    friend std::ostream& operator<<(std::ostream& os, const Efficiency& e) {
        return os << e.m_kml << " km/L";
    }
};


class EvEfficiency {
private:
    double m_km_per_kwh;
    static constexpr double MILE_TO_KM = 1.609344;

    explicit EvEfficiency(double km_per_kwh) : m_km_per_kwh(km_per_kwh) {
        if( !std::isfinite(km_per_kwh) || km_per_kwh <= 0.0 ){
            throw std::invalid_argument("EV efficiency must be positive");
        }
    }

public:
    static EvEfficiency fromKmkWh(double v) { return EvEfficiency(v); }
    static EvEfficiency fromWhkm(double v) {
        if (!std::isfinite(v) || v <= 0.0) {
            throw std::invalid_argument("Wh/km must be finite and positive");
        }
        return EvEfficiency(1000.0 / v);
    }
    static EvEfficiency fromKwh100km(double v) {
        if (!std::isfinite(v) || v <= 0.0) {
            throw std::invalid_argument("kWh/100km must be finite and positive");
        }
        return EvEfficiency(100.0 / v);
    }
    static EvEfficiency fromMpKwh(double v) { return EvEfficiency(v * MILE_TO_KM); }

    constexpr double toKmkWh() const noexcept { return m_km_per_kwh; }
    constexpr double toWhkm() const noexcept { return 1000.0 / m_km_per_kwh; }
    constexpr double toKwh100km() const noexcept { return 100.0 / m_km_per_kwh; }
    constexpr double toMpKwh() const noexcept { return m_km_per_kwh / MILE_TO_KM; }

    bool operator==(const EvEfficiency& other) const noexcept { return m_km_per_kwh == other.m_km_per_kwh; }
    bool operator!=(const EvEfficiency& other) const noexcept { return m_km_per_kwh != other.m_km_per_kwh; }
    bool operator<(const EvEfficiency& other) const noexcept { return m_km_per_kwh < other.m_km_per_kwh; }
    bool operator<=(const EvEfficiency& other) const noexcept { return m_km_per_kwh <= other.m_km_per_kwh; }
    bool operator>(const EvEfficiency& other) const noexcept { return m_km_per_kwh > other.m_km_per_kwh; }
    bool operator>=(const EvEfficiency& other) const noexcept { return m_km_per_kwh >= other.m_km_per_kwh; }

    friend std::ostream& operator<<(std::ostream& os, const EvEfficiency& e) {
        return os << e.m_km_per_kwh << " km/kWh";
    }
};


class Energy {
private:
    double m_joules;
    static constexpr double WH_TO_JOULES = 3600.0;
    static constexpr double KWH_TO_JOULES = 3600000.0;

    explicit Energy(double joules) : m_joules(joules) {
        if (!std::isfinite(joules)) {
            throw std::invalid_argument("Energy must be finite");
        }
        if (joules < 0.0) {
            throw std::invalid_argument("Energy must be non-negative");
        }
    }

public:
    static Energy fromJoules(double v) { return Energy(v); }
    static Energy fromWh(double v) { return Energy(v * WH_TO_JOULES); }
    static Energy fromKwh(double v) { return Energy(v * KWH_TO_JOULES); }

    constexpr double toJoules() const noexcept { return m_joules; }
    constexpr double toWh() const noexcept { return m_joules / WH_TO_JOULES; }
    constexpr double toKwh() const noexcept { return m_joules / KWH_TO_JOULES; }

    bool operator==(const Energy& other) const noexcept { return m_joules == other.m_joules; }
    bool operator!=(const Energy& other) const noexcept { return m_joules != other.m_joules; }
    bool operator<(const Energy& other) const noexcept { return m_joules < other.m_joules; }
    bool operator<=(const Energy& other) const noexcept { return m_joules <= other.m_joules; }
    bool operator>(const Energy& other) const noexcept { return m_joules > other.m_joules; }
    bool operator>=(const Energy& other) const noexcept { return m_joules >= other.m_joules; }

    friend std::ostream& operator<<(std::ostream& os, const Energy& e) {
        return os << e.m_joules << " J";
    }
};


class Voltage {
private:
    double m_volts;
    static constexpr double MV_TO_VOLTS = 0.001;
    static constexpr double KV_TO_VOLTS = 1000.0;

    explicit Voltage(double volts) : m_volts(volts) {
        if (!std::isfinite(volts)) {
            throw std::invalid_argument("Voltage must be finite");
        }
        if (volts < 0.0) {
            throw std::invalid_argument("Voltage must be non-negative");
        }
    }

public:
    static Voltage fromVolts(double v) { return Voltage(v); }
    static Voltage fromMillivolts(double v) { return Voltage(v * MV_TO_VOLTS); }
    static Voltage fromKilovolts(double v) { return Voltage(v * KV_TO_VOLTS); }

    constexpr double toVolts() const noexcept { return m_volts; }
    constexpr double toMillivolts() const noexcept { return m_volts / MV_TO_VOLTS; }
    constexpr double toKilovolts() const noexcept { return m_volts / KV_TO_VOLTS; }

    bool operator==(const Voltage& other) const noexcept { return m_volts == other.m_volts; }
    bool operator!=(const Voltage& other) const noexcept { return m_volts != other.m_volts; }
    bool operator<(const Voltage& other) const noexcept { return m_volts < other.m_volts; }
    bool operator<=(const Voltage& other) const noexcept { return m_volts <= other.m_volts; }
    bool operator>(const Voltage& other) const noexcept { return m_volts > other.m_volts; }
    bool operator>=(const Voltage& other) const noexcept { return m_volts >= other.m_volts; }

    friend std::ostream& operator<<(std::ostream& os, const Voltage& v) {
        return os << v.m_volts << " V";
    }
};


class Current {
private:
    double m_amps;
    static constexpr double MA_TO_AMPS = 0.001;

    explicit Current(double amps) : m_amps(amps) {
        if (!std::isfinite(amps)) {
            throw std::invalid_argument("Current must be finite");
        }
    }

public:
    static Current fromAmps(double v) { return Current(v); }
    static Current fromMilliamps(double v) { return Current(v * MA_TO_AMPS); }

    constexpr double toAmps() const noexcept { return m_amps; }
    constexpr double toMilliamps() const noexcept { return m_amps / MA_TO_AMPS; }

    bool operator==(const Current& other) const noexcept { return m_amps == other.m_amps; }
    bool operator!=(const Current& other) const noexcept { return m_amps != other.m_amps; }
    bool operator<(const Current& other) const noexcept { return m_amps < other.m_amps; }
    bool operator<=(const Current& other) const noexcept { return m_amps <= other.m_amps; }
    bool operator>(const Current& other) const noexcept { return m_amps > other.m_amps; }
    bool operator>=(const Current& other) const noexcept { return m_amps >= other.m_amps; }

    friend std::ostream& operator<<(std::ostream& os, const Current& c) {
        return os << c.m_amps << " A";
    }
};


class Volume {
private:
    double m_liters;
    static constexpr double US_GAL_TO_L = 3.785411784;
    static constexpr double IMP_GAL_TO_L = 4.54609;
    explicit Volume(double l) : m_liters(l) {
        if (!std::isfinite(l)) {
            throw std::invalid_argument("Volume must be finite");
        }
        if (l < 0.0) {
            throw std::invalid_argument("Volume must be non-negative");
        }
    }

public:
    static Volume fromLiters(double v) { return Volume(v); }
    static Volume fromMl(double v) { return Volume(v / 1000.0); }
    static Volume fromUsGallons(double v) { return Volume(v * US_GAL_TO_L); }
    static Volume fromImpGallons(double v) { return Volume(v * IMP_GAL_TO_L); }

    constexpr double toLiters() const noexcept { return m_liters; }
    constexpr double toMl() const noexcept { return m_liters * 1000.0; }
    constexpr double toUsGallons() const noexcept { return m_liters / US_GAL_TO_L; }
    constexpr double toImpGallons() const noexcept { return m_liters / IMP_GAL_TO_L; }

    bool operator==(const Volume& other) const noexcept { return m_liters == other.m_liters; }
    bool operator!=(const Volume& other) const noexcept { return m_liters != other.m_liters; }
    bool operator<(const Volume& other) const noexcept { return m_liters < other.m_liters; }
    bool operator<=(const Volume& other) const noexcept { return m_liters <= other.m_liters; }
    bool operator>(const Volume& other) const noexcept { return m_liters > other.m_liters; }
    bool operator>=(const Volume& other) const noexcept { return m_liters >= other.m_liters; }

    friend std::ostream& operator<<(std::ostream& os, const Volume& v) {
        return os << v.m_liters << " L";
    }
};


class Time {
private:
    double m_sec;
    explicit Time(double s) : m_sec(s) {
        if (!std::isfinite(s) || s < 0.0) throw std::invalid_argument("Time must be finite and non-negative");
    }

public:
    static Time fromSeconds(double v) { return Time(v); }
    static Time fromMinutes(double v) { return Time(v * 60.0); }
    static Time fromHours(double v) { return Time(v * 3600.0); }

    constexpr double toSeconds() const noexcept { return m_sec; }
    constexpr double toMinutes() const noexcept { return m_sec / 60.0; }
    constexpr double toHours() const noexcept { return m_sec / 3600.0; }

    bool operator==(const Time& other) const noexcept { return m_sec == other.m_sec; }
    bool operator!=(const Time& other) const noexcept { return m_sec != other.m_sec; }
    bool operator<(const Time& other) const noexcept { return m_sec < other.m_sec; }
    bool operator<=(const Time& other) const noexcept { return m_sec <= other.m_sec; }
    bool operator>(const Time& other) const noexcept { return m_sec > other.m_sec; }
    bool operator>=(const Time& other) const noexcept { return m_sec >= other.m_sec; }

    friend std::ostream& operator<<(std::ostream& os, const Time& t) {
        return os << t.m_sec << " s";
    }
};


class Acceleration {
private:
    double m_a;

    explicit Acceleration(double a) : m_a(a) {
        if (!std::isfinite(a)) throw std::invalid_argument("Acceleration must be finite");
    }

public:
    static Acceleration fromMs2(double a) { return Acceleration(a); }
    static Acceleration fromSpeedAndTime(const Speed& s, const Time& t) {
        if (t.toSeconds() == 0.0) {
            throw std::invalid_argument("Time cannot be zero");
        }
        return Acceleration(s.toMs() / t.toSeconds());
    }
    constexpr double toMs2() const noexcept { return m_a; }

    bool operator==(const Acceleration& other) const noexcept { return m_a == other.m_a; }
    bool operator!=(const Acceleration& other) const noexcept { return m_a != other.m_a; }
    bool operator<(const Acceleration& other) const noexcept { return m_a < other.m_a; }
    bool operator<=(const Acceleration& other) const noexcept { return m_a <= other.m_a; }
    bool operator>(const Acceleration& other) const noexcept { return m_a > other.m_a; }
    bool operator>=(const Acceleration& other) const noexcept { return m_a >= other.m_a; }

    friend std::ostream& operator<<(std::ostream& os, const Acceleration& acc) {
        return os << acc.m_a << " m/s^2";
    }
};


// --- operator overloads

// Acceleration * Time = Speed
inline Speed operator*(const Acceleration& a, const Time& t) {
    return Speed::fromMs(a.toMs2() * t.toSeconds());
}

inline Speed operator*(const Time& t, const Acceleration& a) {
    return a * t;
}

// Speed / Time = Acceleration
inline Acceleration operator/(const Speed& s, const Time& t) {
    if (t.toSeconds() == 0.0) throw std::invalid_argument("Time cannot be zero");
    return Acceleration::fromMs2(s.toMs() / t.toSeconds());
}

// Speed / Acceleration = Time
inline Time operator/(const Speed& s, const Acceleration& a) {
    if (a.toMs2() == 0.0) throw std::invalid_argument("Acceleration cannot be zero");
    return Time::fromSeconds(s.toMs() / a.toMs2());
}

// Speed * Time = Distance
inline Distance operator*(const Speed& s, const Time& t) {
    return Distance::fromMeters(s.toMs() * t.toSeconds());
}

inline Distance operator*(const Time& t, const Speed& s) {
    return s * t;
}

// Distance / Time = Speed
inline Speed operator/(const Distance& d, const Time& t) {
    if (t.toSeconds() == 0.0) throw std::invalid_argument("Time cannot be zero");
    return Speed::fromMs(d.toMeters() / t.toSeconds());
}

// Distance / Speed = Time
inline Time operator/(const Distance& d, const Speed& s) {
    if (s.toMs() == 0.0) throw std::invalid_argument("Speed cannot be zero");
    return Time::fromSeconds(d.toMeters() / s.toMs());
}
// Power * Time = Energy
inline Energy operator*(const Power& p, const Time& t) {
    return Energy::fromJoules(p.toKw() * 1000.0 * t.toSeconds());
}

inline Energy operator*(const Time& t, const Power& p) {
    return p * t;
}

// Energy / Power = Time
inline Time operator/(const Energy& e, const Power& p) {
    if (p.toKw() == 0.0) throw std::invalid_argument("Power cannot be zero");
    return Time::fromSeconds(e.toJoules() / (p.toKw() * 1000.0));
}

// Energy / Time = Power
inline Power operator/(const Energy& e, const Time& t) {
    if (t.toSeconds() == 0.0) throw std::invalid_argument("Time cannot be zero");
    return Power::fromKw(e.toJoules() / t.toSeconds() / 1000.0);
}

// Energy * EvEfficiency = Distance
inline Distance operator*(const Energy& e, const EvEfficiency& ev) {
    return Distance::fromMeters(e.toKwh() * ev.toKmkWh() * 1000.0);
}

inline Distance operator*(const EvEfficiency& ev, const Energy& e) {
    return e * ev;
}

// Distance / EvEfficiency = Energy
inline Energy operator/(const Distance& d, const EvEfficiency& ev) {
    return Energy::fromJoules(d.toKm() / ev.toKmkWh() * 3600000.0);
}

// Distance / Energy = EvEfficiency
inline EvEfficiency operator/(const Distance& d, const Energy& e) {
    if (e.toJoules() == 0.0) throw std::invalid_argument("Energy cannot be zero");
    return EvEfficiency::fromKmkWh(d.toKm() / e.toKwh());
}

// Voltage * Current = Power
inline Power operator*(const Voltage& v, const Current& c) {
    return Power::fromKw(v.toVolts() * c.toAmps() / 1000.0);
}

inline Power operator*(const Current& c, const Voltage& v) {
    return v * c;
}

// Power / Voltage = Current
inline Current operator/(const Power& p, const Voltage& v) {
    if (v.toVolts() == 0.0) throw std::invalid_argument("Voltage cannot be zero");
    return Current::fromAmps(p.toKw() * 1000.0 / v.toVolts());
}

// Power / Current = Voltage
inline Voltage operator/(const Power& p, const Current& c) {
    if (c.toAmps() == 0.0) throw std::invalid_argument("Current cannot be zero");
    return Voltage::fromVolts(p.toKw() * 1000.0 / c.toAmps());
}


// --- Ratio (same dimension division -> scalar) ---

inline double operator/(const Distance& a, const Distance& b) {
    if (b.toMeters() == 0.0) throw std::invalid_argument("Distance cannot be zero");
    return a.toMeters() / b.toMeters();
}

inline double operator/(const Mass& a, const Mass& b) {
    if (b.toKg() == 0.0) throw std::invalid_argument("Mass cannot be zero");
    return a.toKg() / b.toKg();
}

inline double operator/(const Speed& a, const Speed& b) {
    if (b.toMs() == 0.0) throw std::invalid_argument("Speed cannot be zero");
    return a.toMs() / b.toMs();
}

inline double operator/(const Time& a, const Time& b) {
    if (b.toSeconds() == 0.0) throw std::invalid_argument("Time cannot be zero");
    return a.toSeconds() / b.toSeconds();
}

inline double operator/(const Pressure& a, const Pressure& b) {
    if (b.toKpa() == 0.0) throw std::invalid_argument("Pressure cannot be zero");
    return a.toKpa() / b.toKpa();
}

inline double operator/(const Power& a, const Power& b) {
    if (b.toKw() == 0.0) throw std::invalid_argument("Power cannot be zero");
    return a.toKw() / b.toKw();
}

inline double operator/(const Torque& a, const Torque& b) {
    if (b.toNm() == 0.0) throw std::invalid_argument("Torque cannot be zero");
    return a.toNm() / b.toNm();
}

inline double operator/(const Angle& a, const Angle& b) {
    if (b.toRadians() == 0.0) throw std::invalid_argument("Angle cannot be zero");
    return a.toRadians() / b.toRadians();
}

inline double operator/(const Acceleration& a, const Acceleration& b) {
    if (b.toMs2() == 0.0) throw std::invalid_argument("Acceleration cannot be zero");
    return a.toMs2() / b.toMs2();
}

inline double operator/(const Efficiency& a, const Efficiency& b) {
    if (b.toKml() == 0.0) throw std::invalid_argument("Efficiency cannot be zero");
    return a.toKml() / b.toKml();
}

inline double operator/(const EvEfficiency& a, const EvEfficiency& b) {
    if (b.toKmkWh() == 0.0) throw std::invalid_argument("EV efficiency cannot be zero");
    return a.toKmkWh() / b.toKmkWh();
}

inline double operator/(const Volume& a, const Volume& b) {
    if (b.toLiters() == 0.0) throw std::invalid_argument("Volume cannot be zero");
    return a.toLiters() / b.toLiters();
}

inline double operator/(const Energy& a, const Energy& b) {
    if (b.toJoules() == 0.0) throw std::invalid_argument("Energy cannot be zero");
    return a.toJoules() / b.toJoules();
}

inline double operator/(const Voltage& a, const Voltage& b) {
    if (b.toVolts() == 0.0) throw std::invalid_argument("Voltage cannot be zero");
    return a.toVolts() / b.toVolts();
}

inline double operator/(const Current& a, const Current& b) {
    if (b.toAmps() == 0.0) throw std::invalid_argument("Current cannot be zero");
    return a.toAmps() / b.toAmps();
}

// Acceleration - Acceleration
inline Acceleration operator-(const Acceleration& a, const Acceleration& b) {
    return Acceleration::fromMs2(a.toMs2() - b.toMs2());
}

// Acceleration + Acceleration
inline Acceleration operator+(const Acceleration& a, const Acceleration& b) {
    return Acceleration::fromMs2(a.toMs2() + b.toMs2());
}

// Pressure - Pressure
inline Pressure operator-(const Pressure& a, const Pressure& b) {
    return Pressure::fromKpa(a.toKpa() - b.toKpa());
}

// Pressure + Pressure
inline Pressure operator+(const Pressure& a, const Pressure& b) {
    return Pressure::fromKpa(a.toKpa() + b.toKpa());
}

// Power - Power
inline Power operator-(const Power& a, const Power& b) {
    return Power::fromKw(a.toKw() - b.toKw());
}

// Power + Power
inline Power operator+(const Power& a, const Power& b) {
    return Power::fromKw(a.toKw() + b.toKw());
}

// Torque - Torque
inline Torque operator-(const Torque& a, const Torque& b) {
    return Torque::fromNm(a.toNm() - b.toNm());
}

// Torque + Torque
inline Torque operator+(const Torque& a, const Torque& b) {
    return Torque::fromNm(a.toNm() + b.toNm());
}

// Angle - Angle
inline Angle operator-(const Angle& a, const Angle& b) {
    return Angle::fromRadians(a.toRadians() - b.toRadians());
}

// Angle + Angle
inline Angle operator+(const Angle& a, const Angle& b) {
    return Angle::fromRadians(a.toRadians() + b.toRadians());
}

// Volume - Volume
inline Volume operator-(const Volume& a, const Volume& b) {
    return Volume::fromLiters(a.toLiters() - b.toLiters());
}

// Volume + Volume
inline Volume operator+(const Volume& a, const Volume& b) {
    return Volume::fromLiters(a.toLiters() + b.toLiters());
}

// Energy - Energy
inline Energy operator-(const Energy& a, const Energy& b) {
    return Energy::fromJoules(a.toJoules() - b.toJoules());
}

// Energy + Energy
inline Energy operator+(const Energy& a, const Energy& b) {
    return Energy::fromJoules(a.toJoules() + b.toJoules());
}

// Voltage - Voltage
inline Voltage operator-(const Voltage& a, const Voltage& b) {
    return Voltage::fromVolts(a.toVolts() - b.toVolts());
}

// Voltage + Voltage
inline Voltage operator+(const Voltage& a, const Voltage& b) {
    return Voltage::fromVolts(a.toVolts() + b.toVolts());
}

// Current - Current
inline Current operator-(const Current& a, const Current& b) {
    return Current::fromAmps(a.toAmps() - b.toAmps());
}

// Current + Current
inline Current operator+(const Current& a, const Current& b) {
    return Current::fromAmps(a.toAmps() + b.toAmps());
}

// Speed - Speed
inline Speed operator-(const Speed& a, const Speed& b) {
    return Speed::fromMs(a.toMs() - b.toMs());
}

// Speed + Speed
inline Speed operator+(const Speed& a, const Speed& b) {
    return Speed::fromMs(a.toMs() + b.toMs());
}

// Distance - Distance
inline Distance operator-(const Distance& a, const Distance& b) {
    return Distance::fromMeters(a.toMeters() - b.toMeters());
}

// Distance + Distance
inline Distance operator+(const Distance& a, const Distance& b) {
    return Distance::fromMeters(a.toMeters() + b.toMeters());
}

// Time - Time
inline Time operator-(const Time& a, const Time& b) {
    return Time::fromSeconds(a.toSeconds() - b.toSeconds());
}

// Time + Time
inline Time operator+(const Time& a, const Time& b) {
    return Time::fromSeconds(a.toSeconds() + b.toSeconds());
}

// Mass - Mass
inline Mass operator-(const Mass& a, const Mass& b) {
    return Mass::fromKg(a.toKg() - b.toKg());
}

// Mass + Mass
inline Mass operator+(const Mass& a, const Mass& b) {
    return Mass::fromKg(a.toKg() + b.toKg());
}

// Compound assignment
inline Speed& operator+=(Speed& a, const Speed& b) {
    a = a + b;
    return a;
}

inline Speed& operator-=(Speed& a, const Speed& b) {
    a = a - b;
    return a;
}

inline Distance& operator+=(Distance& a, const Distance& b) {
    a = a + b;
    return a;
}

inline Distance& operator-=(Distance& a, const Distance& b) {
    a = a - b;
    return a;
}

inline Time& operator+=(Time& a, const Time& b) {
    a = a + b;
    return a;
}

inline Time& operator-=(Time& a, const Time& b) {
    a = a - b;
    return a;
}

inline Mass& operator+=(Mass& a, const Mass& b) {
    a = a + b;
    return a;
}

inline Mass& operator-=(Mass& a, const Mass& b) {
    a = a - b;
    return a;
}

inline Acceleration& operator+=(Acceleration& a, const Acceleration& b) {
    a = a + b;
    return a;
}

inline Acceleration& operator-=(Acceleration& a, const Acceleration& b) {
    a = a - b;
    return a;
}

inline Pressure& operator+=(Pressure& a, const Pressure& b) {
    a = a + b;
    return a;
}

inline Pressure& operator-=(Pressure& a, const Pressure& b) {
    a = a - b;
    return a;
}

inline Power& operator+=(Power& a, const Power& b) {
    a = a + b;
    return a;
}

inline Power& operator-=(Power& a, const Power& b) {
    a = a - b;
    return a;
}

inline Torque& operator+=(Torque& a, const Torque& b) {
    a = a + b;
    return a;
}

inline Torque& operator-=(Torque& a, const Torque& b) {
    a = a - b;
    return a;
}

inline Angle& operator+=(Angle& a, const Angle& b) {
    a = a + b;
    return a;
}

inline Angle& operator-=(Angle& a, const Angle& b) {
    a = a - b;
    return a;
}

inline Volume& operator+=(Volume& a, const Volume& b) {
    a = a + b;
    return a;
}

inline Volume& operator-=(Volume& a, const Volume& b) {
    a = a - b;
    return a;
}

// Speed * scalar / scalar * Speed
inline Speed operator*(const Speed& s, double scalar) {
    return Speed::fromMs(s.toMs() * scalar);
}

inline Speed operator*(double scalar, const Speed& s) {
    return s * scalar;
}

// Speed / scalar
inline Speed operator/(const Speed& s, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Speed::fromMs(s.toMs() / scalar);
}

// Distance * scalar / scalar * Distance
inline Distance operator*(const Distance& d, double scalar) {
    return Distance::fromMeters(d.toMeters() * scalar);
}

inline Distance operator*(double scalar, const Distance& d) {
    return d * scalar;
}

// Distance / scalar
inline Distance operator/(const Distance& d, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Distance::fromMeters(d.toMeters() / scalar);
}

// Acceleration * scalar / scalar * Acceleration
inline Acceleration operator*(const Acceleration& a, double scalar) {
    return Acceleration::fromMs2(a.toMs2() * scalar);
}

inline Acceleration operator*(double scalar, const Acceleration& a) {
    return a * scalar;
}

// Acceleration / scalar
inline Acceleration operator/(const Acceleration& a, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Acceleration::fromMs2(a.toMs2() / scalar);
}

// Time * scalar / scalar * Time
inline Time operator*(const Time& t, double scalar) {
    return Time::fromSeconds(t.toSeconds() * scalar);
}

inline Time operator*(double scalar, const Time& t) {
    return t * scalar;
}

// Time / scalar
inline Time operator/(const Time& t, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Time::fromSeconds(t.toSeconds() / scalar);
}

// Mass * scalar / scalar * Mass
inline Mass operator*(const Mass& m, double scalar) {
    return Mass::fromKg(m.toKg() * scalar);
}

inline Mass operator*(double scalar, const Mass& m) {
    return m * scalar;
}

// Mass / scalar
inline Mass operator/(const Mass& m, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Mass::fromKg(m.toKg() / scalar);
}


// Pressure * scalar / scalar * Pressure
inline Pressure operator*(const Pressure& p, double scalar) {
    return Pressure::fromKpa(p.toKpa() * scalar);
}

inline Pressure operator*(double scalar, const Pressure& p) {
    return p * scalar;
}

inline Pressure operator/(const Pressure& p, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Pressure::fromKpa(p.toKpa() / scalar);
}

// Power * scalar / scalar * Power
inline Power operator*(const Power& p, double scalar) {
    return Power::fromKw(p.toKw() * scalar);
}

inline Power operator*(double scalar, const Power& p) {
    return p * scalar;
}

inline Power operator/(const Power& p, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Power::fromKw(p.toKw() / scalar);
}

// Energy * scalar / scalar * Energy
inline Energy operator*(const Energy& e, double scalar) {
    return Energy::fromJoules(e.toJoules() * scalar);
}

inline Energy operator*(double scalar, const Energy& e) {
    return e * scalar;
}

inline Energy operator/(const Energy& e, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Energy::fromJoules(e.toJoules() / scalar);
}

// Voltage * scalar / scalar * Voltage
inline Voltage operator*(const Voltage& v, double scalar) {
    return Voltage::fromVolts(v.toVolts() * scalar);
}

inline Voltage operator*(double scalar, const Voltage& v) {
    return v * scalar;
}

inline Voltage operator/(const Voltage& v, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Voltage::fromVolts(v.toVolts() / scalar);
}

// Current * scalar / scalar * Current
inline Current operator*(const Current& c, double scalar) {
    return Current::fromAmps(c.toAmps() * scalar);
}

inline Current operator*(double scalar, const Current& c) {
    return c * scalar;
}

inline Current operator/(const Current& c, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Current::fromAmps(c.toAmps() / scalar);
}

// Torque * scalar / scalar * Torque
inline Torque operator*(const Torque& t, double scalar) {
    return Torque::fromNm(t.toNm() * scalar);
}

inline Torque operator*(double scalar, const Torque& t) {
    return t * scalar;
}

inline Torque operator/(const Torque& t, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Torque::fromNm(t.toNm() / scalar);
}

// Angle * scalar / scalar * Angle
inline Angle operator*(const Angle& a, double scalar) {
    return Angle::fromRadians(a.toRadians() * scalar);
}

inline Angle operator*(double scalar, const Angle& a) {
    return a * scalar;
}

inline Angle operator/(const Angle& a, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Angle::fromRadians(a.toRadians() / scalar);
}

// Volume * scalar / scalar * Volume
inline Volume operator*(const Volume& v, double scalar) {
    return Volume::fromLiters(v.toLiters() * scalar);
}

inline Volume operator*(double scalar, const Volume& v) {
    return v * scalar;
}

inline Volume operator/(const Volume& v, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Volume::fromLiters(v.toLiters() / scalar);
}

// Efficiency * scalar / scalar * Efficiency
inline Efficiency operator*(const Efficiency& e, double scalar) {
    return Efficiency::fromKml(e.toKml() * scalar);
}

inline Efficiency operator*(double scalar, const Efficiency& e) {
    return e * scalar;
}

inline Efficiency operator/(const Efficiency& e, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return Efficiency::fromKml(e.toKml() / scalar);
}

// EV efficiency * scalar / scalar * EV efficiency
inline EvEfficiency operator*(const EvEfficiency& e, double scalar) {
    return EvEfficiency::fromKmkWh(e.toKmkWh() * scalar);
}

inline EvEfficiency operator*(double scalar, const EvEfficiency& e) {
    return e * scalar;
}

inline EvEfficiency operator/(const EvEfficiency& e, double scalar) {
    if (scalar == 0.0) throw std::invalid_argument("Division by zero");
    return EvEfficiency::fromKmkWh(e.toKmkWh() / scalar);
}


// Scalar compound assignment
inline Speed& operator*=(Speed& s, double scalar) {
    s = s * scalar;
    return s;
}

inline Speed& operator/=(Speed& s, double scalar) {
    s = s / scalar;
    return s;
}

inline Distance& operator*=(Distance& d, double scalar) {
    d = d * scalar;
    return d;
}

inline Distance& operator/=(Distance& d, double scalar) {
    d = d / scalar;
    return d;
}

inline Acceleration& operator*=(Acceleration& a, double scalar) {
    a = a * scalar;
    return a;
}

inline Acceleration& operator/=(Acceleration& a, double scalar) {
    a = a / scalar;
    return a;
}

inline Time& operator*=(Time& t, double scalar) {
    t = t * scalar;
    return t;
}

inline Time& operator/=(Time& t, double scalar) {
    t = t / scalar;
    return t;
}

inline Mass& operator*=(Mass& m, double scalar) {
    m = m * scalar;
    return m;
}

inline Mass& operator/=(Mass& m, double scalar) {
    m = m / scalar;
    return m;
}

inline Pressure& operator*=(Pressure& p, double scalar) {
    p = p * scalar;
    return p;
}

inline Pressure& operator/=(Pressure& p, double scalar) {
    p = p / scalar;
    return p;
}

inline Power& operator*=(Power& p, double scalar) {
    p = p * scalar;
    return p;
}

inline Power& operator/=(Power& p, double scalar) {
    p = p / scalar;
    return p;
}

inline Torque& operator*=(Torque& t, double scalar) {
    t = t * scalar;
    return t;
}

inline Torque& operator/=(Torque& t, double scalar) {
    t = t / scalar;
    return t;
}

inline Angle& operator*=(Angle& a, double scalar) {
    a = a * scalar;
    return a;
}

inline Angle& operator/=(Angle& a, double scalar) {
    a = a / scalar;
    return a;
}

inline Volume& operator*=(Volume& v, double scalar) {
    v = v * scalar;
    return v;
}

inline Volume& operator/=(Volume& v, double scalar) {
    v = v / scalar;
    return v;
}

inline Efficiency& operator*=(Efficiency& e, double scalar) {
    e = e * scalar;
    return e;
}

inline Efficiency& operator/=(Efficiency& e, double scalar) {
    e = e / scalar;
    return e;
}

inline EvEfficiency& operator*=(EvEfficiency& e, double scalar) {
    e = e * scalar;
    return e;
}

inline EvEfficiency& operator/=(EvEfficiency& e, double scalar) {
    e = e / scalar;
    return e;
}

#endif // UNIT_CONVERSION_HPP
