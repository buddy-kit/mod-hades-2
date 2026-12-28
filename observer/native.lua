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

-- Session totals stay outside game tables and reset when CurrentRun changes.
local observed, events, enemyHook, heroHook, manaHook, healHook
-- Match the additive stack to the exact hit. Nested procs can replace the last
-- calculation, so unmatched samples are ignored.
local calcHook, calculated, stack
local function remember(hit, ...)
    calculated, stack = hit, damageMultipliers
    return ...
end
local function collectBase(hit, source)
    if hit ~= calculated or hit.EffectName or hit.PureDamage or hit.IgnoreFutureModifiers
        or type(stack) ~= "number" or stack < 1 or stack > 100 or not WeaponSets then return end
    calculated = nil
    if source == "ProjectileTorchGhostExplosion" or source == "ProjectileTorchGhostLargeExplosion" then return end
    local function record(slot, weapons)
        for _, name in ipairs(weapons or {}) do
            if name == hit.SourceWeapon then
                local amount = hit.DamageAmount
                local base = amount / stack
                local range = hit.DistanceToAttackerSquared
                events[slot] = (events[slot] or 0) + amount
                events[slot.."Base"] = (events[slot.."Base"] or 0) + base
                events[slot.."Samples"] = (events[slot.."Samples"] or 0) + 1
                if type(range) == "number" and range >= 0 then
                    events[slot.."Ranged"] = (events[slot.."Ranged"] or 0) + amount
                    if range <= 430 * 430 then
                        events[slot.."Close"] = (events[slot.."Close"] or 0) + base
                    end
                end
                return true
            end
        end
    end
    if not record("Attack", WeaponSets.HeroPrimaryWeapons) then
        record("Special", WeaponSets.HeroSecondaryWeapons)
    end
end
local function enemy(_, hit)
    if not events or observed ~= CurrentRun or hit.AttackerTable ~= observed.Hero
        or not hit.DamageAmount or hit.DamageAmount <= 0 then return end
    events.Hits = events.Hits + 1
    if hit.IsCrit then events.Crits = events.Crits + 1 end
    if hit.IsDoubleDamage then events.Doubles = events.Doubles + 1 end
    local source = hit.SourceProjectile
    if source == "MassiveSlamBlast" or source == "MassiveSlamBlastCast"
        or source == "HephSprintBlast" or source == "HephLeapBlast" then
        events.BlastHits = events.BlastHits + 1
    else
        collectBase(hit, source)
    end
end
local function incoming(victim, hit)
    if not events or observed ~= CurrentRun or victim ~= observed.Hero then return end
    local overkill = math.max(0, hit.OverkillAmount or 0)
    events.Overkill = events.Overkill + overkill
    if hit.PureDamage
        or hit.HealthProtected or not hit.DamageAmount or hit.DamageAmount <= 0 then return end
    events.Wounds = events.Wounds + 1
    for i = 1, 4 do
        local key = "Shave" .. i
        events[key] = (events[key] or 0) + math.max(0, math.min(i, hit.DamageAmount - 1) - overkill)
    end
end
local function track(fn, observe)
    return function(...)
        pcall(observe, ...)
        return fn(...)
    end
end
local function magick(run, before)
    if events and observed == run and run == CurrentRun and before then
        local delta = run.Hero.Mana - before
        events.Spent = events.Spent + math.max(0, -delta)
        events.Gained = events.Gained + math.max(0, delta)
    end
end
local function afterMana(run, before, ...)
    pcall(magick, run, before)
    return ...
end
-- Measure applied deltas after the callback, preserving nil and multiple results.
local function measured(fn, healing)
    local function record(session, unit, hp, armor)
        if events == session and hp and unit.Health then
            if healing then
                session.Healed = session.Healed + math.max(0, unit.Health - hp)
            else
                session.EnemyHP = session.EnemyHP + math.max(0, hp - unit.Health)
                session.ArmorDamage = session.ArmorDamage + math.max(0, armor - (unit.HealthBuffer or 0))
            end
        end
    end
    local function finish(session, unit, hp, armor, ...)
        pcall(record, session, unit, hp, armor)
        return ...
    end
    return function(unit, hit, ...)
        if events and observed == CurrentRun and type(unit) == "table" and type(hit) == "table"
            and ((healing and unit == observed.Hero) or (not healing and hit.AttackerTable == observed.Hero)) then
            return finish(events, unit, unit.Health, unit.HealthBuffer or 0, fn(unit, hit, ...))
        end
        return fn(unit, hit, ...)
    end
end
local function start(run)
    if observed == run then return end
    observed, events, calculated = run, {}, nil
    if not calcHook and type(CalculateDamageMultipliers) == "function" then
        local base = CalculateDamageMultipliers
        calcHook = function(...)
            local _, _, _, hit = ...
            return remember(hit, base(...))
        end
        CalculateDamageMultipliers = calcHook
    end
    if type(DamageEnemy) == "function" then
        if not enemyHook then
            enemyHook = track(measured(DamageEnemy, false), enemy)
            DamageEnemy = enemyHook
        end
        events.EnemyHP, events.ArmorDamage = 0, 0
        events.Hits, events.Crits, events.Doubles, events.BlastHits = 0, 0, 0, 0
    end
    if type(DamageHero) == "function" then
        if not heroHook then
            heroHook = track(DamageHero, incoming)
            DamageHero = heroHook
        end
        events.Wounds, events.Overkill = 0, 0
    end
    if type(Heal) == "function" then
        if not healHook then
            healHook = measured(Heal, true)
            Heal = healHook
        end
        events.Healed = 0
    end
    if type(ManaDelta) == "function" then
        if not manaHook then
            local base = ManaDelta
            manaHook = function(...)
                local current = CurrentRun
                local before = current and current.Hero and current.Hero.Mana
                return afterMana(current, before, base(...))
            end
            ManaDelta = manaHook
        end
        events.Spent, events.Gained = 0, 0
    end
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
    local events = cards.counters(h, events)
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
                rows[#rows+1] = name .. ",,,0," .. number(math.ceil(price))
            end
        end
    end
    if #rows == 0 or #rows > 12 then return end
    table.sort(rows)
    return "shop|gold," .. gold .. "|" .. table.concat(rows, "|")
end

local function exits(run)
    if not HasHeroTraitValue or HasHeroTraitValue("HiddenRoomReward") then return end
    local rows = {}
    for _, door in pairs(MapState.OfferedExitDoors or {}) do
        if door.ReadyToUse and not door.Locked and not door.Unavailable then
            local room = door.Room
            local cost = door.HealthCost
            local blocked = cost and run.Hero.Health <= cost
            local reward = "Hidden"
            if door.Name == "SecretDoor" then
                reward = "TrialUpgrade"
            elseif room and not (room.HideRewardPreview or door.HideRewardPreview
                or room.NextRoomSet or room.RewardPreviewOverride or room.CageRewards)
                and door.RewardPreviewIconIds and #door.RewardPreviewIconIds == 1 then
                reward = id(room.ChosenRewardType)
                if reward == "Boon" then reward = id(room.ForceLootName) end
                if reward == "" or reward == "Devotion" then reward = "Hidden" end
            end
            rows[#rows+1] = reward .. ",,," .. (blocked and "1" or "0") .. "," .. number(cost)
        end
    end
    if #rows == 0 or #rows > 8 then return end
    table.sort(rows)
    return "door|" .. table.concat(rows, "|")
end

local menuScreen, menuPicks, menuLoot
local function snapshot()
    local run = CurrentRun
    local hero, room = run and run.Hero, run and run.CurrentRoom
    if CurrentHubRoom or not hero or not room or not run.RunDepthCache or hero.IsDead or run.Cleared
        or (HubRoomData and HubRoomData[room.Name])
        or not GameState or not MapState or room.RoomSetName == "Hub" then
        observed, events, menuScreen, menuLoot, calculated = nil, nil, nil, nil, nil
        return "idle"
    end
    start(run)
    local held, left, used = {}, 0, 0
    for _, trait in pairs(hero.Traits or {}) do
        if type(trait) == "table" and id(trait.Name) ~= "" then held[#held+1] = trait.Name end
    end
    table.sort(held)
    for _ in pairs(hero.LastStands or {}) do left = left + 1 end
    for _, n in pairs(room.LastStandsUsed or {}) do used = used + n end
    local history = run.LootChoiceHistory or {}
    local pick = ""
    if history[#history] then
        for _, choice in pairs(history[#history].UpgradeChoices or {}) do
            if tostring(choice.Chosen) == "true" then pick = id(choice.Name) end
        end
    end
    local gold = number(GameState.Resources and GameState.Resources.Money or 0)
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
    if ok and stats then offer = stats .. "|" .. (offer or "none") end
    return table.concat({number((GameState.CompletedRunsCache or #(GameState.RunHistory or {}))+1),
        id(room.Name), number(run.RunDepthCache), number(run.GameplayTime),
        number(hero.Health).."/"..number(hero.MaxHealth), number(left).."/"..number(hero.MaxLastStands),
        number(hero.LastStandsUsed), number(used), gold, number(run.NumRerolls),
        number(#history), pick, table.concat(held, ","), offer or "none"}, "|")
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
