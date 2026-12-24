--[[ @summary Minimal starter Luau mod for Simoder SDK 0.4.0 (simoder-luau-v1). ]]
local exports = {}

--[[ @summary Called once when the mod generation is activated. ]]
function exports.onEnable()
    simoder.log("minimal-luau enabled for " .. simoder.modId)
end

--[[ @summary Called on each scheduled script turn. @param dt Elapsed step seconds. ]]
function exports.onTick(dt: number)
    if dt < 0 then
        simoder.log("unexpected negative delta")
    end
end

--[[ @summary Called once before the mod generation is retired. ]]
function exports.onDisable()
    simoder.log("minimal-luau disabled")
end

return exports
