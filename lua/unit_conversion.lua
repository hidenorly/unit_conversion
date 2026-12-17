--[[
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
]]

-- Sign policy (identical in all language implementations, not configurable;
-- see README "Sign policy"):
--   Non-negative (>= 0): Speed, Mass, Distance, Pressure, Power, Torque, Volume, Time, Energy, Voltage
--   Strictly positive (> 0): Efficiency, EvEfficiency
--   Lower-bounded: Temperature >= -273.15 C (absolute zero)
--   Signed (finite only): Acceleration, Angle, Current

local M = {}
M.VERSION = "1.0.0"

local function check(v, name)
    if v ~= v or v == math.huge or v == -math.huge then error(name .. " must be finite") end
    return v
end

local create_value -- forward declaration; defined below

local function create_arithmetic_value(cls, value)
    -- Arithmetic results must satisfy the same domain rules as factory
    -- construction (the library sign policy), so route through
    -- create_value instead of building the object directly.
    return create_value(cls, value)
end

local function create_class(name)
    local cls = {__type = name}
    cls.__index = cls
    cls.__add = function(a, b)
        if getmetatable(a) ~= cls or getmetatable(b) ~= cls then
            error("Invalid addition")
        end
        return create_arithmetic_value(cls, a.val + b.val)
    end

    cls.__sub = function(a, b)
        if getmetatable(a) ~= cls or getmetatable(b) ~= cls then
            error("Invalid subtraction")
        end
        return create_arithmetic_value(cls, a.val - b.val)
    end
    cls.__eq = function(a, b)
        local meta_a = getmetatable(a)
        local meta_b = getmetatable(b)
        if meta_a == meta_b then
            return a.val == b.val
        end
        return false
    end
    cls.__lt = function(a, b)
        local meta_a = getmetatable(a)
        local meta_b = getmetatable(b)
        if meta_a == meta_b then
            return a.val < b.val
        end
        error("Invalid comparison")
    end
    cls.__le = function(a, b)
        local meta_a = getmetatable(a)
        local meta_b = getmetatable(b)
        if meta_a == meta_b then
            return a.val <= b.val
        end
        error("Invalid comparison")
    end
    cls.__tostring = function(a)
        return string.format("%s(%f)", a.__type, a.val)
    end
    return cls
end

create_value = function(cls, value)
    if cls == M.Speed then
        return M.Speed.fromMs(value)
    elseif cls == M.Temperature then
        return M.Temperature.fromCelsius(value)
    elseif cls == M.Mass then
        return M.Mass.fromKg(value)
    elseif cls == M.Distance then
        return M.Distance.fromMeters(value)
    elseif cls == M.Pressure then
        return M.Pressure.fromKpa(value)
    elseif cls == M.Power then
        return M.Power.fromKw(value)
    elseif cls == M.Torque then
        return M.Torque.fromNm(value)
    elseif cls == M.Angle then
        return M.Angle.fromRadians(value)
    elseif cls == M.Efficiency then
        return M.Efficiency.fromKml(value)
    elseif cls == M.EvEfficiency then
        return M.EvEfficiency.fromKmkWh(value)
    elseif cls == M.Energy then
        return M.Energy.fromJoules(value)
    elseif cls == M.Voltage then
        return M.Voltage.fromVolts(value)
    elseif cls == M.Current then
        return M.Current.fromAmps(value)
    elseif cls == M.Volume then
        return M.Volume.fromLiters(value)
    elseif cls == M.Time then
        return M.Time.fromSeconds(value)
    elseif cls == M.Acceleration then
        return M.Acceleration.fromMs2(value)
    end

    error("Unsupported type")
end

local function setup_meta(cls)
    cls.__mul = function(a, b)
        local meta_a = getmetatable(a)
        local meta_b = getmetatable(b)

        if meta_a == cls and type(b) == "number" then
            return create_value(cls, a.val * b)
        elseif type(a) == "number" and meta_b == cls then
            return create_value(cls, a * b.val)
        end

        error("Invalid multiplication")
    end

    cls.__div = function(a, b)
        local meta_a = getmetatable(a)
        local meta_b = getmetatable(b)

        if meta_a == cls and type(b) == "number" then
            if b == 0 then
                error("Division by zero")
            end

            return create_value(cls, a.val / b)
        end

        error("Invalid division")
    end

    return cls
end

-- Speed
M.Speed = setup_meta(create_class("Speed"))
function M.Speed.fromMs(v)
    check(v, "Speed")
    if v < 0 then error("Speed must be non-negative") end
    return setmetatable({val = v}, M.Speed)
end
function M.Speed.fromKmH(v) return M.Speed.fromMs(v / 3.6) end
function M.Speed.fromMph(v) return M.Speed.fromMs(v * 0.44704) end
function M.Speed:toMs() return self.val end
function M.Speed:toKmH() return self.val * 3.6 end
function M.Speed:toMph() return self.val / 0.44704 end

M.Speed.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Speed and meta_b == M.Time then
        return M.Distance.fromMeters(a.val * b.val)
    end
    if meta_b == M.Speed and meta_a == M.Time then
        return M.Distance.fromMeters(b.val * a.val)
    end
    if meta_a == M.Speed and type(b) == "number" then
        return M.Speed.fromMs(a.val * b)
    elseif type(a) == "number" and meta_b == M.Speed then
        return M.Speed.fromMs(a * b.val)
    end
    error("Invalid multiplication")
end

M.Speed.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)

    -- Speed / Speed = dimensionless ratio
    if meta_a == M.Speed and meta_b == M.Speed then
        if b.val == 0 then error("Speed cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Speed and meta_b == M.Time then
        if b.val == 0 then error("Time cannot be zero") end
        return M.Acceleration.fromMs2(a.val / b.val)
    elseif meta_a == M.Speed and meta_b == M.Acceleration then
        if b.val == 0 then error("Acceleration cannot be zero") end
        return M.Time.fromSeconds(a.val / b.val)
    elseif meta_a == M.Speed and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Speed.fromMs(a.val / b)
    end
    error("Invalid division")
end


-- Temperature
M.Temperature = setup_meta(create_class("Temperature"))
function M.Temperature.fromCelsius(v)
    check(v, "Temperature")
    if v < -273.15 then error("Temperature below absolute zero or invalid") end
    return setmetatable({val = v}, M.Temperature)
end
function M.Temperature.fromFahrenheit(v) return M.Temperature.fromCelsius((v - 32.0) / 1.8) end
function M.Temperature.fromKelvin(v) return M.Temperature.fromCelsius(v - 273.15) end
function M.Temperature:toCelsius() return self.val end
function M.Temperature:toFahrenheit() return self.val * 1.8 + 32.0 end
function M.Temperature:toKelvin() return self.val + 273.15 end
M.Temperature.__add = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)

    if meta_a == M.Temperature and meta_b == M.Temperature then
        return M.Temperature.fromCelsius(a.val + b.val)
    end

    error("Invalid temperature addition")
end

M.Temperature.__sub = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)

    if meta_a == M.Temperature and meta_b == M.Temperature then
        return M.Temperature.fromCelsius(a.val - b.val)
    end

    error("Invalid temperature subtraction")
end

-- Mass
M.Mass = setup_meta(create_class("Mass"))
function M.Mass.fromKg(v)
    check(v, "Mass")
    if v < 0 then error("Mass must be non-negative") end
    return setmetatable({val = v}, M.Mass)
end
function M.Mass.fromGram(v) return M.Mass.fromKg(v * 0.001) end
function M.Mass.fromLb(v) return M.Mass.fromKg(v * 0.45359237) end
function M.Mass.fromOz(v) return M.Mass.fromKg(v * 0.028349523125) end
function M.Mass:toKg() return self.val end
function M.Mass:toGram() return self.val / 0.001 end
function M.Mass:toLb() return self.val / 0.45359237 end
function M.Mass:toOz() return self.val / 0.028349523125 end

M.Mass.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Mass and meta_b == M.Mass then
        if b.val == 0 then error("Mass cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Mass and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Mass.fromKg(a.val / b)
    end
    error("Invalid division")
end


-- Distance
M.Distance = setup_meta(create_class("Distance"))
function M.Distance.fromMeters(v)
    check(v, "Distance")
    if v < 0 then error("Distance must be non-negative") end
    return setmetatable({val = v}, M.Distance)
end
function M.Distance.fromKm(v) return M.Distance.fromMeters(v * 1000.0) end
function M.Distance.fromMile(v) return M.Distance.fromMeters(v * 1609.344) end
function M.Distance.fromFeet(v) return M.Distance.fromMeters(v * 0.3048) end
function M.Distance.fromInch(v) return M.Distance.fromMeters(v * 0.0254) end
function M.Distance.fromMm(v) return M.Distance.fromMeters(v * 0.001) end
function M.Distance:toMeters() return self.val end
function M.Distance:toKm() return self.val / 1000.0 end
function M.Distance:toMile() return self.val / 1609.344 end
function M.Distance:toFeet() return self.val / 0.3048 end
function M.Distance:toInch() return self.val / 0.0254 end
function M.Distance:toMm() return self.val / 0.001 end

M.Distance.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Distance and type(b) == "number" then
        return M.Distance.fromMeters(a.val * b)
    elseif type(a) == "number" and meta_b == M.Distance then
        return M.Distance.fromMeters(a * b.val)
    end
    error("Invalid multiplication")
end

M.Distance.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Distance and meta_b == M.Distance then
        if b.val == 0 then error("Distance cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Distance and meta_b == M.Speed then
        if b.val == 0 then error("Speed cannot be zero") end
        return M.Time.fromSeconds(a.val / b.val)
    elseif meta_a == M.Distance and meta_b == M.Time then
        if b.val == 0 then error("Time cannot be zero") end
        return M.Speed.fromMs(a.val / b.val)
    elseif meta_a == M.Distance and meta_b == M.EvEfficiency then
        return M.Energy.fromJoules(a.val / 1000.0 / b.val * 3600000.0)
    elseif meta_a == M.Distance and meta_b == M.Energy then
        if b.val == 0 then error("Energy cannot be zero") end
        return M.EvEfficiency.fromKmkWh(a.val / 1000.0 / (b.val / 3600000.0))
    elseif meta_a == M.Distance and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Distance.fromMeters(a.val / b)
    end
    error("Invalid division")
end


-- Pressure
M.Pressure = setup_meta(create_class("Pressure"))
function M.Pressure.fromKpa(v)
    check(v, "Pressure")
    if v < 0 then error("Pressure must be non-negative") end
    return setmetatable({val = v}, M.Pressure)
end
function M.Pressure.fromBar(v) return M.Pressure.fromKpa(v * 100.0) end
function M.Pressure.fromPsi(v) return M.Pressure.fromKpa(v * 6.894757293168361) end
function M.Pressure:toKpa() return self.val end
function M.Pressure:toBar() return self.val / 100.0 end
function M.Pressure:toPsi() return self.val / 6.894757293168361 end


-- Power
M.Power = setup_meta(create_class("Power"))
function M.Power.fromKw(v)
    check(v, "Power")
    if v < 0 then error("Power must be non-negative") end
    return setmetatable({val = v}, M.Power)
end
function M.Power.fromPs(v) return M.Power.fromKw(v * 0.73549875) end
function M.Power.fromHp(v) return M.Power.fromKw(v * 0.7456998715822702) end
function M.Power:toKw() return self.val end
function M.Power:toPs() return self.val / 0.73549875 end
function M.Power:toHp() return self.val / 0.7456998715822702 end

M.Power.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Power and meta_b == M.Time then
        return M.Energy.fromJoules(a.val * 1000.0 * b.val)
    elseif meta_a == M.Time and meta_b == M.Power then
        return M.Energy.fromJoules(b.val * 1000.0 * a.val)
    elseif meta_a == M.Power and type(b) == "number" then
        return M.Power.fromKw(a.val * b)
    elseif type(a) == "number" and meta_b == M.Power then
        return M.Power.fromKw(a * b.val)
    end
    error("Invalid multiplication")
end

M.Power.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Power and meta_b == M.Voltage then
        if b.val == 0 then error("Voltage cannot be zero") end
        return M.Current.fromAmps(a.val * 1000.0 / b.val)
    elseif meta_a == M.Power and meta_b == M.Current then
        if b.val == 0 then error("Current cannot be zero") end
        return M.Voltage.fromVolts(a.val * 1000.0 / b.val)
    elseif meta_a == M.Power and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Power.fromKw(a.val / b)
    end
    error("Invalid division")
end


-- Torque
M.Torque = setup_meta(create_class("Torque"))
function M.Torque.fromNm(v)
    check(v, "Torque")
    if v < 0 then error("Torque must be non-negative") end
    return setmetatable({val = v}, M.Torque)
end
function M.Torque.fromKgfm(v) return M.Torque.fromNm(v * 9.80665) end
function M.Torque.fromLbft(v) return M.Torque.fromNm(v * 1.3558179483314003) end
function M.Torque:toNm() return self.val end
function M.Torque:toKgfm() return self.val / 9.80665 end
function M.Torque:toLbft() return self.val / 1.3558179483314003 end


-- Angle
M.Angle = setup_meta(create_class("Angle"))
function M.Angle.fromRadians(v)
    return setmetatable({val = check(v, "Angle")}, M.Angle)
end
function M.Angle.fromDegrees(v) return M.Angle.fromRadians(v * (math.pi / 180.0)) end
function M.Angle:toRadians() return self.val end
function M.Angle:toDegrees() return self.val / (math.pi / 180.0) end

function M.Angle:normalized()
    local r = self.val % (2.0 * math.pi)
    if r < 0.0 then
        r = r + (2.0 * math.pi)
    end
    return M.Angle.fromRadians(r)
end

function M.Angle:normalizedSigned()
    local r = (self.val + math.pi) % (2.0 * math.pi)
    if r < 0.0 then
        r = r + (2.0 * math.pi)
    end
    return M.Angle.fromRadians(r - math.pi)
end


-- Efficiency
M.Efficiency = setup_meta(create_class("Efficiency"))
function M.Efficiency.fromKml(v)
    check(v, "Efficiency")
    if v <= 0 then error("Must be positive") end
    return setmetatable({val = v}, M.Efficiency)
end
function M.Efficiency.fromL100km(v)
    check(v, "L/100km")
    if v <= 0.0 then
        error("L/100km must be positive")
    end
    return M.Efficiency.fromKml(100.0 / v)
end

function M.Efficiency.fromMpg(v) return M.Efficiency.fromKml(v * 0.425143707430272) end
function M.Efficiency.fromMpgUs(v) return M.Efficiency.fromMpg(v) end
function M.Efficiency.fromMpgImp(v) return M.Efficiency.fromKml(v * 0.3540061899346471) end
function M.Efficiency:toKml() return self.val end
function M.Efficiency:toL100km() return 100.0 / self.val end
function M.Efficiency:toMpg() return self.val / 0.425143707430272 end
function M.Efficiency:toMpgUs() return self:toMpg() end
function M.Efficiency:toMpgImp() return self.val / 0.3540061899346471 end
M.Efficiency.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Efficiency and meta_b == M.Efficiency then
        if b.val == 0 then error("Efficiency cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Efficiency and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Efficiency.fromKml(a.val / b)
    end
    error("Invalid division")
end


-- EvEfficiency
M.EvEfficiency = setup_meta(create_class("EvEfficiency"))
function M.EvEfficiency.fromKmkWh(v)
    check(v, "EvEfficiency")
    if v <= 0 then error("Must be positive") end
    return setmetatable({val = v}, M.EvEfficiency)
end
function M.EvEfficiency.fromWhkm(v)
    check(v, "Wh/km")
    if v <= 0.0 then
        error("Wh/km must be positive")
    end
    return M.EvEfficiency.fromKmkWh(1000.0 / v)
end
function M.EvEfficiency.fromKwh100km(v)
    check(v, "kWh/100km")
    if v <= 0.0 then
        error("kWh/100km must be positive")
    end
    return M.EvEfficiency.fromKmkWh(100.0 / v)
end
function M.EvEfficiency.fromMpKwh(v) return M.EvEfficiency.fromKmkWh(v * 1.609344) end
function M.EvEfficiency:toKmkWh() return self.val end
function M.EvEfficiency:toWhkm() return 1000.0 / self.val end
function M.EvEfficiency:toKwh100km() return 100.0 / self.val end
function M.EvEfficiency:toMpKwh() return self.val / 1.609344 end
M.EvEfficiency.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.EvEfficiency and meta_b == M.EvEfficiency then
        if b.val == 0 then error("EvEfficiency cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.EvEfficiency and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.EvEfficiency.fromKmkWh(a.val / b)
    end
    error("Invalid division")
end

M.EvEfficiency.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.EvEfficiency and meta_b == M.Energy then
        return M.Distance.fromMeters(b.val / 3600000.0 * a.val * 1000.0)
    elseif meta_a == M.EvEfficiency and type(b) == "number" then
        return M.EvEfficiency.fromKmkWh(a.val * b)
    elseif type(a) == "number" and meta_b == M.EvEfficiency then
        return M.EvEfficiency.fromKmkWh(a * b.val)
    end
    error("Invalid multiplication")
end


-- Energy
M.Energy = setup_meta(create_class("Energy"))
function M.Energy.fromJoules(v)
    check(v, "Energy")
    if v < 0 then error("Energy must be non-negative") end
    return setmetatable({val = v}, M.Energy)
end
function M.Energy.fromWh(v) return M.Energy.fromJoules(v * 3600.0) end
function M.Energy.fromKwh(v) return M.Energy.fromJoules(v * 3600000.0) end
function M.Energy:toJoules() return self.val end
function M.Energy:toWh() return self.val / 3600.0 end
function M.Energy:toKwh() return self.val / 3600000.0 end

M.Energy.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Energy and meta_b == M.EvEfficiency then
        return M.Distance.fromMeters(a.val / 3600000.0 * b.val * 1000.0)
    elseif meta_a == M.EvEfficiency and meta_b == M.Energy then
        return M.Distance.fromMeters(b.val / 3600000.0 * a.val * 1000.0)
    elseif meta_a == M.Energy and type(b) == "number" then
        return M.Energy.fromJoules(a.val * b)
    elseif type(a) == "number" and meta_b == M.Energy then
        return M.Energy.fromJoules(a * b.val)
    end
    error("Invalid multiplication")
end

M.Energy.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Energy and meta_b == M.Energy then
        if b.val == 0 then error("Energy cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Energy and meta_b == M.Power then
        if b.val == 0 then error("Power cannot be zero") end
        return M.Time.fromSeconds(a.val / (b.val * 1000.0))
    elseif meta_a == M.Energy and meta_b == M.Time then
        if b.val == 0 then error("Time cannot be zero") end
        return M.Power.fromKw(a.val / b.val / 1000.0)
    elseif meta_a == M.Energy and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Energy.fromJoules(a.val / b)
    end
    error("Invalid division")
end


-- Voltage
M.Voltage = setup_meta(create_class("Voltage"))
function M.Voltage.fromVolts(v)
    check(v, "Voltage")
    if v < 0 then error("Voltage must be non-negative") end
    return setmetatable({val = v}, M.Voltage)
end
function M.Voltage.fromMillivolts(v) return M.Voltage.fromVolts(v * 0.001) end
function M.Voltage.fromKilovolts(v) return M.Voltage.fromVolts(v * 1000.0) end
function M.Voltage:toVolts() return self.val end
function M.Voltage:toMillivolts() return self.val / 0.001 end
function M.Voltage:toKilovolts() return self.val / 1000.0 end

M.Voltage.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Voltage and meta_b == M.Current then
        return M.Power.fromKw(a.val * b.val / 1000.0)
    elseif meta_a == M.Current and meta_b == M.Voltage then
        return M.Power.fromKw(b.val * a.val / 1000.0)
    elseif meta_a == M.Voltage and type(b) == "number" then
        return M.Voltage.fromVolts(a.val * b)
    elseif type(a) == "number" and meta_b == M.Voltage then
        return M.Voltage.fromVolts(a * b.val)
    end
    error("Invalid multiplication")
end

M.Voltage.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Voltage and meta_b == M.Voltage then
        if b.val == 0 then error("Voltage cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Voltage and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Voltage.fromVolts(a.val / b)
    end
    error("Invalid division")
end

-- Current
M.Current = setup_meta(create_class("Current"))
function M.Current.fromAmps(v)
    return setmetatable({val = check(v, "Current")}, M.Current)
end
function M.Current.fromMilliamps(v) return M.Current.fromAmps(v * 0.001) end
function M.Current:toAmps() return self.val end
function M.Current:toMilliamps() return self.val / 0.001 end

M.Current.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Current and meta_b == M.Voltage then
        return M.Power.fromKw(b.val * a.val / 1000.0)
    elseif meta_a == M.Voltage and meta_b == M.Current then
        return M.Power.fromKw(a.val * b.val / 1000.0)
    elseif meta_a == M.Current and type(b) == "number" then
        return M.Current.fromAmps(a.val * b)
    elseif type(a) == "number" and meta_b == M.Current then
        return M.Current.fromAmps(a * b.val)
    end
    error("Invalid multiplication")
end

M.Current.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Current and meta_b == M.Current then
        if b.val == 0 then error("Current cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Current and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Current.fromAmps(a.val / b)
    end
    error("Invalid division")
end


-- Volume
M.Volume = setup_meta(create_class("Volume"))
function M.Volume.fromLiters(v)
    check(v, "Volume")
    if v < 0 then error("Volume must be non-negative") end
    return setmetatable({val = v}, M.Volume)
end
function M.Volume.fromMl(v) return M.Volume.fromLiters(v / 1000.0) end
function M.Volume.fromUsGallons(v) return M.Volume.fromLiters(v * 3.785411784) end
function M.Volume.fromImpGallons(v) return M.Volume.fromLiters(v * 4.54609) end
function M.Volume:toLiters() return self.val end
function M.Volume:toMl() return self.val * 1000.0 end
function M.Volume:toUsGallons() return self.val / 3.785411784 end
function M.Volume:toImpGallons() return self.val / 4.54609 end

M.Volume.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Volume and meta_b == M.Volume then
        if b.val == 0 then error("Volume cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Volume and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Volume.fromLiters(a.val / b)
    end
    error("Invalid division")
end


-- Time
M.Time = setup_meta(create_class("Time"))
function M.Time.fromSeconds(v)
    check(v, "Time")
    if v < 0 then error("Time must be non-negative") end
    return setmetatable({val = v}, M.Time)
end
function M.Time.fromMinutes(v) return M.Time.fromSeconds(v * 60.0) end
function M.Time.fromHours(v) return M.Time.fromSeconds(v * 3600.0) end
function M.Time:toSeconds() return self.val end
function M.Time:toMinutes() return self.val / 60.0 end
function M.Time:toHours() return self.val / 3600.0 end

M.Time.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Time and meta_b == M.Speed then
        return M.Distance.fromMeters(a.val * b.val)
    elseif meta_a == M.Time and meta_b == M.Power then
        return M.Energy.fromJoules(b.val * 1000.0 * a.val)
    elseif meta_a == M.Time and type(b) == "number" then
        return M.Time.fromSeconds(a.val * b)
    elseif type(a) == "number" and meta_b == M.Time then
        return M.Time.fromSeconds(a * b.val)
    end
    error("Invalid multiplication")
end

M.Time.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Time and meta_b == M.Time then
        if b.val == 0 then error("Time cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Time and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Time.fromSeconds(a.val / b)
    end
    error("Invalid division")
end


-- Acceleration
M.Acceleration = setup_meta(create_class("Acceleration"))
function M.Acceleration.fromMs2(v)
    check(v, "Acceleration")
    return setmetatable({val = v}, M.Acceleration)
end
function M.Acceleration.fromSpeedAndTime(s, t)
    if t:toSeconds() == 0 then error("Time cannot be zero") end
    return M.Acceleration.fromMs2(s:toMs() / t:toSeconds())
end
function M.Acceleration:toMs2() return self.val end

M.Acceleration.__mul = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Acceleration and meta_b == M.Time then
        return M.Speed.fromMs(a.val * b.val)
    end
    if meta_b == M.Acceleration and meta_a == M.Time then
        return M.Speed.fromMs(b.val * a.val)
    end
    if meta_a == M.Acceleration and type(b) == "number" then
        return M.Acceleration.fromMs2(a.val * b)
    elseif type(a) == "number" and meta_b == M.Acceleration then
        return M.Acceleration.fromMs2(a * b.val)
    end

    error("Invalid multiplication")
end

M.Acceleration.__div = function(a, b)
    local meta_a = getmetatable(a)
    local meta_b = getmetatable(b)
    if meta_a == M.Acceleration and meta_b == M.Acceleration then
        if b.val == 0 then error("Acceleration cannot be zero") end
        return a.val / b.val
    elseif meta_a == M.Acceleration and type(b) == "number" then
        if b == 0 then error("Division by zero") end
        return M.Acceleration.fromMs2(a.val / b)
    end
    error("Invalid division")
end

return M
