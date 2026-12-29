-- Exercise game callbacks against the compiled Rust bridge without a loader.
local tmp, exe = assert(arg[1]), assert(arg[2])
local tick, shown, draw = 0, nil, nil
_PLUGIN = {plugins_data_mod_folder_path = tmp}
local function noop() end
local function call(f) f() end
local function door(name)
    return {Room={ChosenRewardType=name}, ReadyToUse=true, RewardPreviewIconIds={42}}
end
local hidden = false
local game
game = {
    CurrentRun={Hero={Traits={{Name="StaffSelfHitAspect"}, {Name="ApolloExCastBoon"}}, Health=80, MaxHealth=100}},
    MapState={OfferedExitDoors={door("StackUpgrade"),door("Boon")}},
    HasHeroTraitValue=function() return hidden end,
    ManaDelta=function(n) game.CurrentRun.Hero.Mana=game.CurrentRun.Hero.Mana+n;return nil,n,nil end,
    CreateStoreButtons=noop, CloseStoreScreen=noop,
    CreateBoonLootButtons=function() return nil, "preserved" end,
    CloseUpgradeChoiceScreen=noop, DoUnlockRoomExits=noop, AttemptRerollDoor=noop,
    SpawnStoreItemsInWorld=noop,RemoveStoreItem=noop,LeaveRoom=noop, StartRoom=noop, NemesisTakeRoomExit=noop,
}
game.MapState.OfferedExitDoors[2].Room.ForceLootName="ZeusUpgrade"
local function wrap(key, handler)
    local base = game[key]
    game[key] = function(...) return handler(base, ...) end
end
rom = {game=game, mods={on_all_mods_loaded=call,
    ["SGG_Modding-ModUtil"]={once_loaded={game=call}, mod={Path={Wrap=wrap}}}},
    gui={add_always_draw_imgui=function(f) draw=f end}}
ImGuiWindowFlags={NoDecoration=1,NoInputs=2,AlwaysAutoResize=4,NoSavedSettings=8}
ImGui={GetTime=function() return tick end, SetNextWindowPos=noop, SetNextWindowBgAlpha=noop,
    Begin=function() return true end, End=noop, TextUnformatted=function(s) shown=s end}
dofile("observer/main.lua")
local function frame()
    tick=tick+0.12
    shown=nil
    draw()
    return shown
end
local function advise()
    assert(os.execute(string.format("%q --bridge %q --once",exe,tmp)))
    return frame()
end
game.DoUnlockRoomExits()
assert(not frame())
assert(advise():find("Zeus"))
tick=tick+2
assert(not frame())
game.AttemptRerollDoor()
assert(not frame())
hidden=true
assert(not frame())
local f=assert(io.open(tmp.."/buddy-offer-v1.txt","rb"))
assert(f:read("a")=="")
f:close()
hidden=false
local screen={BlockedIndexes={1}, Components={
    PurchaseButton1={Data={Name="Storm Ring"}}, PurchaseButton2={Data={Name="ZeusWeaponBoon"}}}}
screen.Components.PurchaseButton1.Data.Name="ZeusCastBoon"
local first, second=game.CreateBoonLootButtons(screen,{Name="ZeusUpgrade",UpgradeOptions={{},{}}})
assert(first==nil and second=="preserved")
assert(not frame())
assert(advise():find("Heaven Strike"))
screen.BlockedIndexes={2}
assert(not frame())
assert(advise():find("Storm Ring"))
game.CloseUpgradeChoiceScreen()
assert(not frame())
game.DoUnlockRoomExits()
assert(not frame())
assert(advise():find("Zeus"))
game.NemesisTakeRoomExit()
assert(not frame())
print("Observer passed door, expiry, reroll, hidden reward, blocked row, menu close and lost exit checks")
game.CurrentRun.NumRerolls=2
screen.BlockedIndexes={}
screen.Components.RerollButton={Cost=1,OnPressedFunctionName="AttemptPanelReroll"}
screen.Components.PurchaseButton1.Data.Name="ZeusManaBoltBoon"
screen.Components.PurchaseButton2.Data.Name="ZeusManaBoon"
game.CreateBoonLootButtons(screen,{Name="ZeusUpgrade",UpgradeOptions={{},{}}})
assert(not frame())
assert(advise():find("Ionic Gain"))
screen.Components.PurchaseButton2.Data.Name="DoubleBoltBoon"
assert(not frame())
assert(advise():find("rerolling"))
game.CurrentRun.NumRerolls=0
assert(not frame())
assert(not advise())
game.CloseUpgradeChoiceScreen()
local store={SpawnedStoreItems={{ObjectId=1},{ObjectId=2}}}
game.CurrentRun.CurrentRoom={Store=store}
game.LootObjects={[1]={Name="ZeusUpgrade",ResourceCosts={Money=150}},
                  [2]={Name="StackUpgrade",ResourceCosts={Money=80}}}
local gold=100
game.GetResourceAmount=function() return gold end
game.SpawnStoreItemsInWorld()
assert(not frame())
assert(advise():find("20 gold left"))
gold=170
assert(not frame())
assert(advise():find("Zeus"))
game.LootObjects[1]=nil
assert(not frame())
assert(advise():find("90 gold left"))
game.LeaveRoom()
assert(not frame())
print("Observer passed priced store, purchase and reroll budget checks")
game.CurrentRun.Hero={Traits={{Name="TorchDetonateAspect"}},Health=15,MaxHealth=100,MaxMana=140}
game.CurrentRun.DamageDealtByHeroRecord={ProjectileTorchGhost=500,ProjectileTorchGhostExplosion=500}
screen.Components.PurchaseButton1.Data={Name="ApolloWeaponBoon",AddOutgoingDamageModifiers={ValidWeaponMultiplier=1.4}}
screen.Components.PurchaseButton2.Data={Name="ManaToHealthBoon",Rarity="Common"}
game.CreateBoonLootButtons(screen,{Name="TestUpgrade",UpgradeOptions={{},{}}})
assert(not frame())
local advice=advise()
assert(advice:find("Uncanny Fortitude") and advice:find("20.0%%") and advice:find("28 max HP"),advice)
game.CurrentRun.Hero.Health=100
assert(not frame())
assert(advise():find("Nova Strike"))
game.CloseUpgradeChoiceScreen()
assert(not frame())
print("Observer passed combat scoring and defensive priority")

local well={Components={PurchaseButton2={OnPressedFunctionName="HandleStorePurchase",
    Data={Name="MaxHealthDrop",ResourceCosts={Money=70}}}}}
game.CreateStoreButtons(well)
assert(not frame())
assert(advise():find("100 gold left"))
well.Components.PurchaseButton2.Data.Purchased=true
assert(not frame())
game.CloseStoreScreen()

game.GameState={CompletedRunsCache=4,Resources={Money=170}}
game.CurrentRun.RunDepthCache=2
game.CurrentRun.CurrentRoom={Name="F_Combat04"}
screen.Components.PurchaseButton2.Data={Name="ReserveManaHitShieldBoon",ExtractData={TooltipManaReservation=25}}
game.CurrentRun.GameplayTime=70
game.CurrentRun.Hero.LastStands={{}}
game.CurrentRun.Hero.MaxLastStands=2
game.CurrentRun.Hero.Mana=45
game.GetHeroMaxAvailableMana=function() return 90 end
game.CreateBoonLootButtons(screen,{Name="TestUpgrade",UpgradeOptions={{},{}}})
frame()
local function readframe()
    local f=assert(io.open(tmp.."/buddy-frame-v1.txt","rb"))
    local s=f:read("a")
    f:close()
    return s
end
local live=readframe()
assert(live:find("BUDDY2|5|F_Combat04|2|70|100/100|1/2",1,true),live)
assert(live:find(",90|boon|",1,true) and live:find("ApolloWeaponBoon"),live)
assert(live:find("TooltipManaReservation/25000",1,true),live)
assert(select("#",game.ManaDelta(-5))==3)
game.CloseUpgradeChoiceScreen()
frame()
assert(readframe():find("Spent/50"))
assert(readframe():find("|none",1,true))
game.CurrentHubRoom={}
tick=tick+1
frame()
assert(readframe()=="BUDDY2|idle\n")
