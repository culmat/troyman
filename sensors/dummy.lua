-- Dummy sensor for testing
-- Returns random status every check

local states = {"green", "yellow", "red"}
local last_state = "green"

function sensor_init()
    math.randomseed(time.now())
    print("Dummy sensor initialized: " .. config.name)
end

function sensor_check()
    -- Simulate random status changes
    local rand = math.random()
    
    if rand < 0.7 then
        last_state = "green"
    elseif rand < 0.9 then
        last_state = "yellow"
    else
        last_state = "red"
    end
    
    return last_state
end

function sensor_action()
    print("Dummy sensor action triggered for: " .. config.name)
end

-- Initialize the sensor
sensor_init()
