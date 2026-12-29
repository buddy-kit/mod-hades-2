-- Appended only to the per-launch script copy. No file I/O or gameplay actions.
do
local cards = dofile("observer/details.lua")
local function id(value)
    if type(value) == "string" and #value <= 100 and value:match("^[%w_]+$") then return value end
    return ""
end

local function number(n)
    if type(n) ~= "number" then return "" end
    return tostring(math.max(0, math.floor(n)))
end

local session, handlers, enable = cards.meter(function() return CurrentRun end,
    function() return WeaponSets end, function() return damageMultipliers end)
local function wrap(fn,name)
    if type(fn) ~= "function" then return fn end
    local handler=handlers[name]
    handlers[name]=nil
    if not handler then return fn end
    enable(name)
    return function(...) return handler(fn,...) end
end
local function start(run)
    if not next(handlers) then session(run); return end
    CalculateDamageMultipliers=wrap(CalculateDamageMultipliers,"CalculateDamageMultipliers")
    DamageEnemy=wrap(DamageEnemy,"DamageEnemy")
    DamageHero=wrap(DamageHero,"DamageHero")
    Heal=wrap(Heal,"Heal")
    ManaDelta=wrap(ManaDelta,"ManaDelta")
    session(run)
end

-- Only stable identifiers and tenths of damage cross the observer boundary.
local function combat(run)
    local function encode(t)
        if type(t) ~= "table" then return "" end
        local rows = {}
        for k, v in pairs(t) do
            if type(k) ~= "string" or #k > 100 or id(k) == "" or type(v) ~= "number"
                or v < 0 or v > 1e12 or #rows >= 128 then return "" end
            rows[#rows+1] = k .. "/" .. math.floor(v * 10 + 0.5)
        end
        table.sort(rows)
        return #rows == 0 and "z" or table.concat(rows, "/")
    end
    local dealt = encode(run.DamageDealtByHeroRecord)
    if dealt == "" then return end
    local h = run.Hero
    local function stat(v, scale)
        if type(v) ~= "number" or v < 0 or v > 1e12 then return "" end
        return tostring(math.floor(v * (scale or 1) + 0.5))
    end
    local row = table.concat({"c2", dealt, encode(run.DamageDealtByEnemiesRecord),
        encode(run.DamageTakenFromRecord), encode(run.WeaponsFiredRecord),
        stat(run.TotalDamageTaken, 10), stat(h.MaxMana), stat(h.Mana), stat(h.HealthBuffer)}, ",")
    local events = cards.counters(h, session(run))
    if events then row = row .. "," .. encode(events) end
    local ok, available = pcall(GetHeroMaxAvailableMana)
    if ok and type(available) == "number" and h.MaxMana and available >= 0 and available <= h.MaxMana then
        row = row .. (events and next(events) and "," or ",,") .. stat(available)
    end
    if #row <= 8192 then return row end
end

-- Read the processed multiplier, including rarity and starting levels.
local function power(data)
    local mods = data.AddOutgoingDamageModifiers
    local value = type(mods) == "table" and (mods.ValidWeaponMultiplier or
        (mods.ProximityThreshold == 430 and mods.ProximityMultiplier))
    if type(value) == "number" and value > 1 and value <= 10 then
        return tostring(math.floor((value-1)*1000+0.5))
    end
    return ""
end

local function menu(screen, run)
    local c = screen.Components
    local loot = c and c.PurchaseButton1 and c.PurchaseButton1.LootData
    if not loot or not loot.UpgradeOptions then return end
    local kind = "boon"
    if loot.Name == "WeaponUpgrade" then kind = "hammer"
    elseif id(loot.Name):match("^StackUpgrade") then kind = "pom" end
    local rows, blocked = {kind}, {}
    local btn = c.RerollButton
    if kind == "boon" and btn and btn.OnPressedFunctionName == "AttemptPanelReroll"
        and run.NumRerolls and btn.Cost and btn.Cost > 0 then
        rows[#rows+1] = "roll," .. number(run.NumRerolls) .. "," .. number(math.ceil(btn.Cost))
    end
    for _, index in pairs(screen.BlockedIndexes or {}) do blocked[index] = true end
    if #loot.UpgradeOptions < 1 or #loot.UpgradeOptions > 8 then return end
    for i, opt in ipairs(loot.UpgradeOptions) do
        local button = c["PurchaseButton" .. i]
        if not button or button.LootData ~= loot or not button.Data then return end
        local data = button.Data
        local name, extra = cards.offer(run, button, opt, loot, kind)
        if not name then return end
        local bonus = kind ~= "pom" and power(data) or ""
        rows[#rows+1] = table.concat({name, id(data.Rarity or opt.Rarity),
            id(data.TraitToReplace or opt.TraitToReplace), (opt.Blocked or blocked[i]) and "1" or "0"}, ",") .. (bonus ~= "" and "," .. bonus or "") .. extra
    end
    return table.concat(rows, "|")
end

local function shop(room, gold)
    local items = room.Store and room.Store.SpawnedStoreItems
    if not items or gold == "" then return end
    local rows = {}
    for _, item in pairs(items) do
        local key = item.ObjectId
        local obj = (LootObjects or {})[key] or (MapState.ActiveObstacles or {})[key]
            or (MapState.ActiveConsumables or {})[key]
        local costs = obj and (obj.ResourceCosts or item.ResourceCosts)
        local price = costs and costs.Money
        local name = obj and id(obj.Name)
        if name and name ~= "" and type(price) == "number" and price >= 0
            and not obj.HealthCost and not obj.Unavailable and not obj.Locked and not obj.Purchased then
            local onlyGold = true
            for currency in pairs(costs) do
                if currency ~= "Money" then onlyGold = false end
            end
            if onlyGold then
                if name == "WeaponUpgradeDrop" then name = "WeaponUpgrade" end
                rows[#rows+1] = name .. ",,,0," .. number(math.ceil(price)) .. cards.position(GetLocation,key)
            end
        end
    end
    if #rows == 0 or #rows > 12 then return end
    cards.sort(rows)
    return "shop|gold," .. gold .. "|" .. table.concat(rows, "|")
end

local revealChaos = false
local function exits(run)
    local rows=cards.exits(run, MapState, HasHeroTraitValue, GetLocation, revealChaos)
    if rows then return "door|"..table.concat(rows,"|") end
end

local menuScreen, menuPicks, menuLoot
local function snapshot()
    local run = CurrentRun
    local hero, room = run and run.Hero, run and run.CurrentRoom
    if CurrentHubRoom or not hero or not room or not run.RunDepthCache or hero.IsDead or run.Cleared
        or (HubRoomData and HubRoomData[room.Name])
        or not GameState or not MapState or room.RoomSetName == "Hub" then
        session(nil)
        menuScreen, menuLoot = nil,nil
        return "idle"
    end
    start(run)
    local gold = number(GameState.Resources and GameState.Resources.Money or 0)
    local history = run.LootChoiceHistory or {}
    local screen = ScreenAnchors and ScreenAnchors.ChoiceScreen
    local offer
    if screen then
        local button = screen.Components and screen.Components.PurchaseButton1
        local loot = button and button.LootData
        if screen ~= menuScreen or loot ~= menuLoot then
            menuScreen, menuPicks, menuLoot = screen, #history, loot
        end
        if #history == menuPicks and ActiveScreens and ActiveScreens[screen.Name] == screen then
            offer = menu(screen, run)
        end
    elseif ActiveScreens and ActiveScreens.WellShop then
        local rows = cards.well(ActiveScreens.WellShop)
        if rows and gold ~= "" then offer = "shop|gold," .. gold .. "|" .. table.concat(rows,"|") end
    elseif not next(ActiveScreens or {}) then
        offer = shop(room, gold) or exits(run)
    end
    if not screen then menuScreen, menuLoot = nil, nil end
    local ok, stats = pcall(combat, run)
    return cards.frame(run,GameState,ok and stats,offer)
end

local original, frame, last, warned = draw, 0
local function observe()
    local value = snapshot()
    if value ~= last or frame >= 24 then
        print("BUDDY2|" .. value)
        last, frame = value, 0
    end
end
if type(original) == "function" and type(pcall) == "function" and type(print) == "function" then
    draw = function(...)
        frame = frame + 1
        if frame % 4 == 0 and not pcall(observe) and not warned then
            warned = true
            pcall(print, "BUDDY2|error")
        end
        return original(...)
    end
    pcall(print, "BUDDY2|ready")
end
end
