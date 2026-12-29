-- Compact per-card metadata. Only processed game values, never roll a new trait.
local cards = {}

local function key(s)
    if type(s) == "string" and #s <= 96 and s:match("^[%w_]+$") then return s end
end

local function put(t, k, v, scale)
    if type(v) == "number" and v >= 0 and v <= 4294967295 then
        t[#t+1] = k .. "/" .. math.floor(v * (scale or 1) + 0.5)
    elseif not scale and key(v) then
        t[#t+1] = k .. "/" .. v
    end
end

local function suffix(t)
    return #t > 0 and ",info/" .. table.concat(t, "/") or ""
end

local fields = {"TooltipManaReservation", "Damage", "TooltipDamage", "TooltipDamageBonus", "DamageBonus",
    "Amount", "HealAmount", "Cooldown", "Interval", "Fuse", "ManaCost", "TooltipCost",
    "Duration", "StrikeChance", "MaxStrikes", "EchoThreshold", "Health", "Multiplier", "Mana", "ManaCostAddition", "Bounces", "TooltipFloor"}

local function effects(t, data)
    local extracted = type(data.ExtractData)=="table" and data.ExtractData or {}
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
            if type(rarity)=="table" and type(rarity.Uses)=="number"
                and (rarity.LootName and rarity.LootName==loot.Name or
                    not rarity.LootName and (loot.GodLoot or loot.TreatAsGodLootByShops)) then
                upgrades = upgrades + rarity.Uses
            end
        end
    end
    local controls=button.Screen and button.Screen.Components
    if upgrades>0 and controls and controls.RarifyButton and controls.RarifyButton.Visible then
        put(t,"Rarify",upgrades)
    end
    if level and level > 0 then put(t, "Level", level) end
    local req = data.ActivationRequirements and data.ActivationRequirements[1]
    if req and (not req.Comparison or req.Comparison==">=") then
        put(t,"Requires",req.Value)
        local element = req.Path and req.Path[#req.Path]
        put(t,"Element",element)
        if element and run.Hero.Elements and req.Path[#req.Path-1]=="Elements" then put(t,"Have",run.Hero.Elements[element] or 0) end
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

local function coord(v)
    if type(v)=="number" and math.abs(v)<10000000 then
        return math.floor(v+0.5)
    end
end

function cards.position(get, id, fields)
    local meta = fields or {}
    put(meta,"Object",id)
    if not id then return suffix(meta) end
    local ok, pos = pcall(get,{Id=id})
    if id and ok and type(pos)=="table" then
        local x,y=coord(pos.X),coord(pos.Y)
        if x and y then
            -- Offset signed world coordinates for the unsigned wire format.
            put(meta,"X",x+10000000)
            put(meta,"Y",y+10000000)
        end
    end
    return suffix(meta)
end

function cards.sort(rows)
    table.sort(rows,function(a,b)
        local ax,ay = a:match("/X/(%d+)/Y/(%d+)")
        local bx,by = b:match("/X/(%d+)/Y/(%d+)")
        if ax~=bx then return (tonumber(ax) or math.huge)<(tonumber(bx) or math.huge) end
        if ay~=by then return tonumber(ay)<tonumber(by) end
        return a<b
    end)
end

function cards.exits(run,map,has,get,reveal)
    if not has then return end
    local hidden = has("HiddenRoomReward")
    if hidden and not reveal then return end
    local rows = {}
    for _,door in pairs(map.OfferedExitDoors or {}) do
        if door.ReadyToUse and not door.Locked and not door.Unavailable then
            local room, cost = door.Room, door.HealthCost
            local blocked = cost and run.Hero.Health <= cost
            local reward,meta = "Hidden",{}
            if door.Name == "SecretDoor" then
                reward="TrialUpgrade"
            elseif room and not room.NextRoomSet then
                local preview=key(room.RewardPreviewOverride)
                local visible=not (room.HideRewardPreview or door.HideRewardPreview)
                    and ((door.RewardPreviewIconIds and #door.RewardPreviewIconIds>0)
                        or (door.RewardPreviewAnimName and door.RewardPreviewAnimName~="ChaosPreview"))
                if hidden or (visible and door.RewardPreviewAnimName~='ChaosPreview') then
                    if preview and preview:match("^ClockworkCountdown%d+$") then
                        reward=preview
                    elseif not room.RewardPreviewOverride then
                        local function resolve(typeId,loot)
                            if typeId=="Boon" then return key(loot) end
                            return key(typeId)
                        end
                        if room.CageRewards then
                            for i,r in ipairs(room.CageRewards) do
                                local v=resolve(r.RewardType,r.ForceLootName)
                                if i==1 then reward=v elseif i<=4 then put(meta,"Extra"..i,v) end
                            end
                        elseif room.ChosenRewardType=="Devotion" then
                            local e=room.Encounter or {}
                            reward=key(e.LootAName)
                            put(meta,"Extra2",e.LootBName)
                        else
                            reward=resolve(room.ChosenRewardType,room.ForceLootName)
                            if not reward and door.RewardPreviewAnimName=="StoryPreview" then reward="Story" end
                            if not reward and door.RewardPreviewAnimName=="ShopPreview" then reward="Shop" end
                        end
                        if not reward then reward="Hidden" end
                    end
                    if hidden then put(meta,"Revealed",1) end
                end
            end
            rows[#rows+1]=reward..",,,"..(blocked and "1" or "0")..","..
                (cost and math.ceil(cost) or "")..cards.position(get,door.ObjectId,meta)
        end
    end
    if #rows==0 or #rows>8 then return end
    cards.sort(rows)
    return rows
end

local function id(v) return key(v) or "" end
local function number(v)
    return type(v)=="number" and tostring(math.max(0,math.floor(v))) or ""
end
function cards.frame(run,GameState,stats,offer)
    local hero,room=run.Hero,run.CurrentRoom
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
    if stats then offer = stats .. "|" .. (offer or "none") end
    return table.concat({number((GameState.CompletedRunsCache or #(GameState.RunHistory or {}))+1),
        id(room.Name), number(run.RunDepthCache), number(run.GameplayTime),
        number(hero.Health).."/"..number(hero.MaxHealth), number(left).."/"..number(hero.MaxLastStands),
        number(hero.LastStandsUsed), number(used), gold, number(run.NumRerolls),
        number(#history), pick, table.concat(held, ","), offer or "none"}, "|")
end

-- Keep counters outside the save and preserve the original callback results.
function cards.meter(current, weapons, multiplier)
    local observed, events
    local initial={}
    local function enable(name)
        local groups={DamageEnemy={'Hits','Crits','Doubles','BlastHits','EnemyHP','ArmorDamage'}, DamageHero={'Wounds','Overkill'}, Heal={'Healed'}, ManaDelta={'Spent','Gained'}}
        for _,k in ipairs(groups[name] or {}) do initial[k]=0 end
    end
    -- Match the additive stack to the exact hit. Nested procs can replace the last
    -- calculation, so unmatched samples are ignored.
    local calculated, stack
    local function remember(hit, ...)
        calculated, stack = hit, multiplier()
        return ...
    end
    local function collectBase(hit, source)
        local WeaponSets = weapons()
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
        if not events or observed ~= current() or hit.AttackerTable ~= observed.Hero
            or not hit.DamageAmount or hit.DamageAmount <= 0 then return end
        events.Hits = events.Hits + 1
        if not hit.PureDamage and not hit.HealthProtected and hit.DamageAmount < 50 then
            events.Below50 = (events.Below50 or 0) + 1
            events.Floor50 = (events.Floor50 or 0) + 50 - hit.DamageAmount
        end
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
        if not events or observed ~= current() or victim ~= observed.Hero then return end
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
    local function magick(run, before)
        if events and observed == run and run == current() and before then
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
    local function measured(healing)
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
        return function(fn, unit, hit, ...)
            if events and observed == current() and type(unit) == "table" and type(hit) == "table"
                and ((healing and unit == observed.Hero) or (not healing and hit.AttackerTable == observed.Hero)) then
                return finish(events, unit, unit.Health, unit.HealthBuffer or 0, fn(unit, hit, ...))
            end
            return fn(unit, hit, ...)
        end
    end

    local function session(run)
        if observed~=run then
            observed,calculated=run,nil
            events = run and {} or nil
            if events then for k,v in pairs(initial) do events[k]=v end end
        end
        return events
    end
    local measure=measured(false)
    return session, {
        CalculateDamageMultipliers=function(fn,...)
            local _,_,_,hit=...
            return remember(hit,fn(...))
        end,
        DamageEnemy=function(fn,...)
            pcall(enemy,...)
            return measure(fn,...)
        end,
        DamageHero=function(fn,...)
            pcall(incoming,...)
            return fn(...)
        end,
        Heal=measured(true),
        ManaDelta=function(fn,...)
            local run=current()
            local before=run and run.Hero and run.Hero.Mana
            return afterMana(run,before,fn(...))
        end
    },enable
end

return cards
