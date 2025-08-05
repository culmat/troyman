-- Toggle sensor for manual control
-- Allows manual status changes

local current_status = "green"

function sensor_init()
    current_status = config.default_status or "green"
    print("Toggle sensor initialized: " .. config.name .. " (default: " .. current_status .. ")")
end

function sensor_check()
    return current_status
end

function sensor_action()
    -- Cycle through states: green -> yellow -> red -> green
    if current_status == "green" then
        current_status = "yellow"
    elseif current_status == "yellow" then
        current_status = "red"
    else
        current_status = "green"
    end
    
    print("Toggle sensor " .. config.name .. " switched to: " .. current_status)
end

function set_status(status)
    if status == "green" or status == "yellow" or status == "red" then
        current_status = status
        print("Toggle sensor " .. config.name .. " set to: " .. current_status)
    end
end

-- Initialize the sensor
sensor_init()
