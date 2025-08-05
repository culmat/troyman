-- HTTP sensor for monitoring web endpoints
-- Checks HTTP status codes and response times

function sensor_init()
    print("HTTP sensor initialized: " .. config.name .. " -> " .. config.url)
end

function sensor_check()
    local url = config.url or "http://localhost"
    local timeout = tonumber(config.timeout) or 5000
    
    local response = http.get(url, timeout)
    
    if response.success then
        if response.status >= 200 and response.status < 300 then
            return "green"
        elseif response.status >= 300 and response.status < 500 then
            return "yellow"
        else
            return "red"
        end
    else
        return "red"
    end
end

function sensor_action()
    local url = config.url or "http://localhost"
    print("Opening URL: " .. url)
    -- In a real implementation, this would open the URL in a browser
end

-- Initialize the sensor
sensor_init()
