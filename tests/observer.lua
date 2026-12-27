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
local game = {
    CurrentRun={Hero={Traits={{Name="StaffSelfHitAspect"}, {Name="ApolloExCastBoon"}}, Health=80, MaxHealth=100}},
    MapState={OfferedExitDoors={door("StackUpgrade"),door("Boon")}},
    HasHeroTraitValue=function() return hidden end,
    CreateBoonLootButtons=function() return nil, "preserved" end,
    CloseUpgradeChoiceScreen=noop, DoUnlockRoomExits=noop, AttemptRerollDoor=noop,
    LeaveRoom=noop, StartRoom=noop, NemesisTakeRoomExit=noop,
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
