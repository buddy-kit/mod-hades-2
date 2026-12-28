-- Compact per-card metadata. Only processed game values, never roll a new trait.
local cards = {}

local function key(s)
    if type(s) == "string" and #s <= 96 and s:match("^[%w_]+$") then return s end
end

local function put(t, k, v, scale)
    if type(v) == "number" and v >= 0 and v <= 10000000 then
        t[#t+1] = k .. "/" .. math.floor(v * (scale or 1) + 0.5)
    elseif not scale and key(v) then
        t[#t+1] = k .. "/" .. v
    end
end

local function suffix(t)
    return #t > 0 and ",info/" .. table.concat(t, "/") or ""
end

local fields = {"Damage", "TooltipDamage", "TooltipDamageBonus", "DamageBonus",
    "Amount", "HealAmount", "Cooldown", "Interval", "Fuse", "ManaCost", "TooltipCost",
    "Duration", "StrikeChance", "MaxStrikes", "EchoThreshold", "Health", "Multiplier"}

local function effects(t, data)
    local extracted = data.ExtractData or {}
    local count = 0
    for _, k in ipairs(fields) do
        local v = extracted[k] or data[k]
        if type(v) == "number" and v >= 0 then
            put(t, k, v, 1000)
            count = count + 1
            if count >= 5 then break end
        end
    end
    put(t, "Turns", data.RemainingUses or data.RemainingRooms)
end

function cards.offer(run, button, opt, loot, kind)
    local t, data = {}, button.Data
    local name = key(data.Name or opt.ItemName)
    if opt.SecondaryItemName then
        if opt.Type ~= "TransformingTrait" or not key(opt.SecondaryItemName)
            or not key(opt.ItemName) or name ~= opt.SecondaryItemName then return end
        name = opt.ItemName
        put(t, "Curse", opt.SecondaryItemName)
    end
    if not name then return end
    local level = data.StackNum or button.StackNum or opt.StackNum
    local upgrades = 0
    for _, held in pairs(run.Hero.Traits or {}) do
        if type(held) == "table" then
            if kind == "pom" and held.Name == name and type(held.StackNum) == "number" then
                put(t, "Previous", held.StackNum)
                level = held.StackNum + (loot.StackNum or 1)
            end
            local rarity = held.RarityUpgradeData
            if rarity and type(rarity.Uses) == "number" and (not rarity.LootName or rarity.LootName == loot.Name) then
                upgrades = upgrades + rarity.Uses
            end
        end
    end
    if upgrades > 0 then put(t,"Rarify",upgrades) end
    if level and level > 0 then put(t, "Level", level) end
    local req = data.ActivationRequirements and data.ActivationRequirements[1]
    if req then
        put(t,"Requires",req.Value)
        local element = req.Path and req.Path[#req.Path]
        put(t,"Element",element)
        if element and run.Hero.Elements then put(t,"Have",run.Hero.Elements[element]) end
    end
    effects(t, data)
    return name, suffix(t)
end

function cards.well(screen)
    local rows = {}
    if not screen or not screen.Components then return end
    for i=1,12 do
        local button = screen.Components["PurchaseButton"..i]
        local item = button and button.Data
        if item and button.OnPressedFunctionName == "HandleStorePurchase" and key(item.Name)
            and not item.HealthCost and not item.Purchased then
            local money = item.ResourceCosts and item.ResourceCosts.Money
            for currency in pairs(item.ResourceCosts or {}) do
                if currency ~= "Money" then money = nil end
            end
            if type(money) == "number" and money >= 0 then
                local t = {"Well/1"}
                effects(t,item)
                local blocked = (item.PurchaseRequirements or item.Unavailable or button.Disabled) and "1" or "0"
                rows[#rows+1] = item.Name .. ",,," .. blocked .. "," .. math.ceil(money) .. suffix(t)
            end
        end
    end
    if #rows > 0 then return rows end
end

function cards.counters(hero, events)
    local result = {}
    for k,v in pairs(events or {}) do result[k] = v end
    for _,trait in pairs(hero.Traits or {}) do
        if type(trait) == "table" and key(trait.Name) and #trait.Name <= 90 then
            local rarity = trait.RarityUpgradeData
            local uses = type(rarity) == "table" and rarity.Uses or trait.RemainingUses
            if type(uses) == "number" and uses > 0 then result["Uses_"..trait.Name] = uses end
            local rooms = trait.RemainingRooms
            if type(rooms) == "number" and rooms > 0 then result["Rooms_"..trait.Name] = rooms end
        end
    end
    return next(result) and result
end

return cards
