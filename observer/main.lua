-- Local presentation adapter. The Rust process owns the recommendations.
local game = rom.game
local dir = _PLUGIN.plugins_data_mod_folder_path .. "/"
local offer, hint = dir .. "buddy-offer-v1.txt", dir .. "buddy-hint-v1.txt"
local revision = os and os.time and os.time() * 10000 or 0
local request, pending, message, pulse
local checked, updated = -1, -1
local pack_results = table.pack or function(...) return {n = select('#', ...), ...} end
local unpack_results = table.unpack or unpack

local function write(line)
    local f = io.open(offer, "wb")
    if not f then return end
    f:write(line)
    f:close()
end

local function clear()
    request, pending, message, pulse = nil, nil, nil, nil
    write("")
end

local cards = dofile((_PLUGIN.plugins_mod_folder_path or "observer") .. "/details.lua")
local session, handlers, enable=cards.meter(function() return game.CurrentRun end,
    function() return game.WeaponSets end, function() return game.damageMultipliers end)
local function id(value)
    if type(value) ~= "string" or not value:match("^[%w_]+$") then return "" end
    return value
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
    local ok, available = pcall(game.GetHeroMaxAvailableMana)
    if ok and type(available) == "number" and h.MaxMana and available >= 0 and available <= h.MaxMana then
        row = row .. (events and "," or ",,") .. stat(available)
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

local function snapshot(kind, rows, info)
    local hero, held = game.CurrentRun.Hero, {}
    for _, trait in pairs(hero.Traits or {}) do
        if type(trait) == "table" and id(trait.Name) ~= "" then
            held[#held + 1] = trait.Name
        end
    end
    table.sort(held)
    local hp = math.floor(hero.Health or 0) .. "/" .. math.floor(hero.MaxHealth or 0)
    local ok, stats = pcall(combat, game.CurrentRun)
    if ok and stats then table.insert(rows, 1, stats) end
    if type(hero.LastStands) == "table" and type(hero.MaxLastStands) == "number" then
        local left = 0
        for _ in pairs(hero.LastStands) do left = left + 1 end
        table.insert(rows, 1, "lives," .. left .. "," .. math.floor(hero.MaxLastStands))
    end
    if info then table.insert(rows, 1, info) end
    return table.concat({kind, hp, table.concat(held, ","), table.concat(rows, "|")}, "|")
end

local function menu(screen, loot)
    local kind = "boon"
    if loot.Name == "WeaponUpgrade" then kind = "hammer"
    elseif id(loot.Name):match("^StackUpgrade") then kind = "pom" end
    local rows, blocked = {}, {}
    for _, index in pairs(screen.BlockedIndexes or {}) do blocked[index] = true end
    for i, option in ipairs(loot.UpgradeOptions or {}) do
        local button = screen.Components["PurchaseButton" .. i]
        if not button or not button.Data then return end
        local data = button.Data
        local name, extra = cards.offer(game.CurrentRun, button, option, loot, kind)
        if not name then return end
        local bonus = kind ~= "pom" and power(data) or ""
        rows[#rows + 1] = table.concat({name, id(data.Rarity or option.Rarity),
            id(data.TraitToReplace or option.TraitToReplace), (option.Blocked or blocked[i]) and "1" or "0"}, ",") .. (bonus ~= "" and "," .. bonus or "") .. extra
    end
    if #rows < 1 or #rows > 8 then return end
    local btn = screen.Components.RerollButton
    local rolls = game.CurrentRun.NumRerolls
    if kind == "boon" and btn and btn.OnPressedFunctionName == "AttemptPanelReroll"
        and type(rolls) == "number" and type(btn.Cost) == "number" and btn.Cost > 0 then
        return snapshot(kind, rows, "roll," .. math.floor(rolls) .. "," .. math.ceil(btn.Cost))
    end
    return snapshot(kind, rows)
end

local function shop()
    local room = game.CurrentRun.CurrentRoom
    local store = room and room.Store
    if not store or not store.SpawnedStoreItems or not game.GetResourceAmount then return end
    local gold = game.GetResourceAmount("Money")
    if type(gold) ~= "number" or gold < 0 then return end
    local rows = {}
    for _, entry in pairs(store.SpawnedStoreItems) do
        local obj = (game.MapState.ActiveObstacles or {})[entry.ObjectId]
            or (game.LootObjects or {})[entry.ObjectId] or (game.MapState.ActiveConsumables or {})[entry.ObjectId]
        local costs = obj and (obj.ResourceCosts or entry.ResourceCosts)
        local price = costs and costs.Money
        local key = obj and id(obj.Name)
        if key and key ~= "" and type(price) == "number" and price >= 0
            and not obj.HealthCost and not obj.Unavailable and not obj.Locked and not obj.Purchased then
            local onlyGold = true
            for currency in pairs(costs) do
                if currency ~= "Money" then onlyGold = false end
            end
            if onlyGold then
                if key == "WeaponUpgradeDrop" then key = "WeaponUpgrade" end
                rows[#rows + 1] = key .. ",,,0," .. math.ceil(price) .. cards.position(game.GetLocation,entry.ObjectId)
            end
        end
    end
    if #rows == 0 or #rows > 12 then return end
    cards.sort(rows)
    return snapshot("shop", rows, "gold," .. math.floor(gold))
end


local function doors()
    local reveal = false
    local file = io.open(dir .. "buddy-reveal-v1.txt","rb")
    if file then
        local stamp = tonumber(file:read(16))
        file:close()
        if stamp and os and os.time then reveal = math.abs(os.time()-stamp)<6 end
    end
    local rows=cards.exits(game.CurrentRun,game.MapState,game.HasHeroTraitValue,game.GetLocation,reveal)
    if rows then
        local gold=game.GetResourceAmount and game.GetResourceAmount("Money")
        return snapshot("door",rows,gold and "gold,"..math.floor(gold))
    end
end

local function refresh()
    local nextOffer = pending and pending()
    if not nextOffer then
        if request then clear() end
        return
    end
    if not request or request.body ~= nextOffer then
        revision = revision + 1
        request = {body = nextOffer, wire = "1|" .. revision .. "|" .. nextOffer}
        message, pulse = nil, nil
        write(request.wire)
        return
    end
    local f = io.open(hint, "rb")
    if not f then message = nil; return end
    local text = f:read(18000)
    f:close()
    local line, tick, body = (text or ""):match("^([^\n]+)\n(%d+)\n(.*)$")
    if line ~= request.wire or not body or #body > 500 then message = nil; return end
    if tick ~= pulse then
        updated, message = ImGui.GetTime(), body
        pulse = tick
    end
end

local recorded, lastFrame, sampled = nil, -1, -1
local function record(now)
    local run = game.CurrentRun
    local body = request and request.body
    if now-sampled < 0.4 and recorded == body then return end
    sampled,recorded=now,body
    local room = run and run.CurrentRoom
    local value = "idle"
    if game.GameState and run and run.Hero and room and run.RunDepthCache and not run.Cleared
        and not run.Hero.IsDead and not game.CurrentHubRoom and room.RoomSetName~="Hub"
        and not (game.HubRoomData and game.HubRoomData[room.Name]) then
        local offer
        if body then
            local kind,rows=body:match("^([^|]+)|[^|]*|[^|]*|(.*)$")
            if rows then offer=kind.."|"..rows:gsub("c2,[^|]*|",""):gsub("lives,[^|]*|","") end
        end
        value=cards.frame(run,game.GameState,combat(run),offer)
    end
    if value=="idle" and game.GameState and request then clear() end
    if value==lastFrame or #value>16370 then return end
    local f=io.open(dir.."buddy-frame-v1.txt","wb")
    if f then
        f:write("BUDDY2|"..value.."\n")
        f:close()
        lastFrame=value
    end
end

local function draw()
    local now = ImGui.GetTime()
    if now - checked >= 0.1 then
        checked = now
        if pending and not pcall(refresh) then pcall(clear) end
        pcall(record,now)
    end
    if not pending or not message or message == "" or now - updated > 1 then return end
    ImGui.SetNextWindowPos(12, 12)
    ImGui.SetNextWindowBgAlpha(0.90)
    local flags = ImGuiWindowFlags.NoDecoration + ImGuiWindowFlags.NoInputs
        + ImGuiWindowFlags.AlwaysAutoResize + ImGuiWindowFlags.NoSavedSettings
    if ImGui.Begin("Hades Buddy##choice", flags) then ImGui.TextUnformatted(message) end
    ImGui.End()
end

local function install()
    local util = rom.mods["SGG_Modding-ModUtil"]
    util.once_loaded.game(function()
        for name,handler in pairs(handlers) do
            if type(game[name])=="function" and pcall(util.mod.Path.Wrap,name,handler) then enable(name) end
        end
        local function hook(name, after)
            if not game[name] then return end
            util.mod.Path.Wrap(name, function(base, ...)
                pcall(clear)
                local result = pack_results(base(...))
                if after then pcall(after, ...) end
                return unpack_results(result, 1, result.n)
            end)
        end
        hook("CreateBoonLootButtons", function(screen, loot)
            pending = function() return menu(screen, loot) end
        end)
        hook("CreateStoreButtons", function(screen)
            pending = function()
                local rows = cards.well(screen)
                if rows and game.GetResourceAmount then
                    return snapshot("shop", rows, "gold," .. math.floor(game.GetResourceAmount("Money")))
                end
            end
        end)
        hook("CloseStoreScreen")
        hook("SpawnStoreItemsInWorld", function() pending = shop end)
        hook("RemoveStoreItem", function() pending = shop end)
        hook("DoUnlockRoomExits", function() pending = doors end)
        hook("AttemptRerollDoor", function() pending = doors end)
        for _, name in ipairs({"DestroyBoonLootButtons", "CloseUpgradeChoiceScreen",
                "HandleUpgradeChoiceSelection", "RerollBoonLoot", "StartRoom", "LeaveRoom",
                "AttemptUseDoor", "NemesisTakeRoomExit"}) do hook(name) end
        rom.gui.add_always_draw_imgui(draw)
        pcall(clear)
    end)
end
rom.mods.on_all_mods_loaded(install)
