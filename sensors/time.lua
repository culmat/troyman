-- Time-based sensor
-- Returns status based on current time

function sensor_init()
    print("Time sensor initialized: " .. config.name)
end

function sensor_check()
    local current_hour = time.hour()
    local start_hour = tonumber(config.start_hour) or 9
    local end_hour = tonumber(config.end_hour) or 17
    
    if current_hour >= start_hour and current_hour < end_hour then
        return "green"  -- Business hours
    elseif current_hour >= (start_hour - 1) and current_hour < start_hour then
        return "yellow" -- Starting soon
    elseif current_hour >= end_hour and current_hour < (end_hour + 2) then
        return "yellow" -- Recently ended
    else
        return "red"    -- Off hours
    end
end

function sensor_action()
    local current_hour = time.hour()
    print("Current time: " .. current_hour .. ":00")
end

-- Initialize the sensor
sensor_init()
