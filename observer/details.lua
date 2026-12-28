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

local fields = {"Damage", "TooltipDamage", "TooltipDamageBonus", "DamageBonus",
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
            if rarity and type(rarity.Uses) == "number" and (not rarity.LootName or rarity.LootName == loot.Name) then
                upgrades = upgrades + rarity.Uses
            end
        end
    end
    if upgrades > 0 then put(t,"Rarify",upgrades) end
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
            elseif room and not (room.NextRoomSet or room.CageRewards) then
                local preview=key(room.RewardPreviewOverride)
                local visible=not (room.HideRewardPreview or door.HideRewardPreview)
                    and door.RewardPreviewIconIds and #door.RewardPreviewIconIds==1
                if hidden or visible then
                    if preview and preview:match("^ClockworkCountdown%d+$") then
                        reward=preview
                    elseif not room.RewardPreviewOverride or hidden then
                        reward=key(room.ChosenRewardType)
                        if reward=="Boon" then reward=key(room.ForceLootName) end
                        if not reward or reward=="Devotion" then reward="Hidden" end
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

return cards
