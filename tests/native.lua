local before, frames, called = print, {}, 0
print = function(s) frames[#frames+1] = s end
draw = function(a,b) called = called+1; return a,nil,b end
GameState = {CompletedRunsCache=277, Resources={Money=115}}
CurrentRun = {Hero={Traits={{Name="TorchDetonateAspect"}}, Health=26, MaxHealth=85,
    LastStands={[3]={}}, MaxLastStands=3, LastStandsUsed=2},
    CurrentRoom={Name="F_Combat01",LastStandsUsed={First=1,Second=1}}, RunDepthCache=6, GameplayTime=80, NumRerolls=2}
MapState,ActiveScreens,ScreenAnchors = {}, {}, {}
local hidden = false
HasHeroTraitValue = function() return hidden end
dofile("observer/native.lua")
assert(frames[1]=="BUDDY2|ready")
local function sample(expected)
    local n = called
    for _=1,4 do
        local a,b,c = draw("one",2)
        assert(a=="one" and b==nil and c==2)
    end
    assert(called==n+4)
    local s=frames[#frames]
    assert(s:sub(-#expected)==expected, s)
end
sample("26/85|1/3|2|2|115|2|0||TorchDetonateAspect|none")
CurrentHubRoom={Name="Hub_PreRun"}
sample("|idle")
CurrentHubRoom=nil
sample("|none")
HubRoomData={Hub_Main={}}
CurrentRun.CurrentRoom.Name="Hub_Main"
sample("|idle")
CurrentRun.CurrentRoom.Name="F_Combat01"
sample("|none")
local loot = {Name="DemeterUpgrade",UpgradeOptions={{ItemName="DemeterWeaponBoon"},{ItemName="DemeterManaBoon"}}}
local c = {RerollButton={OnPressedFunctionName="AttemptPanelReroll",Cost=1}}
for i,opt in ipairs(loot.UpgradeOptions) do
    c["PurchaseButton"..i]={LootData=loot,Data={Name=opt.ItemName,Rarity="Common"}}
end
local menu = {Name="UpgradeChoice", Components=c, BlockedIndexes={2}}
ActiveScreens.UpgradeChoice, ScreenAnchors.ChoiceScreen = menu,menu
sample("|boon|roll,2,1|DemeterWeaponBoon,Common,,0|DemeterManaBoon,Common,,1")
loot.Name="WeaponUpgrade"
sample("|hammer|DemeterWeaponBoon,Common,,0|DemeterManaBoon,Common,,1")
loot.Name="StackUpgrade"
sample("|pom|DemeterWeaponBoon,Common,,0|DemeterManaBoon,Common,,1")
CurrentRun.DamageDealtByHeroRecord={ProjectileTorchGhost=52.5}
CurrentRun.TotalDamageTaken=9
CurrentRun.WeaponsFiredRecord={WeaponTorch=3}
loot.Name="DemeterUpgrade"
c.PurchaseButton1.Data.AddOutgoingDamageModifiers={ValidWeaponMultiplier=1.3}
sample("|c2,ProjectileTorchGhost/525,,,WeaponTorch/30,90,,,|boon|roll,2,1|DemeterWeaponBoon,Common,,0,300|DemeterManaBoon,Common,,1")
CurrentRun.LootChoiceHistory={{UpgradeChoices={{Name="DemeterWeaponBoon",Chosen="true"}}}}
sample("|none")
CurrentRun.DamageDealtByHeroRecord=nil
c.PurchaseButton1=nil
sample("|none")
ActiveScreens, ScreenAnchors = {}, {}
CurrentRun.LootChoiceHistory={{UpgradeChoices={{Name="DemeterWeaponBoon",Chosen="true"}}}}
sample("|1|DemeterWeaponBoon|TorchDetonateAspect|none")
MapState.OfferedExitDoors={
    {ReadyToUse=true,Name="SecretDoor",HealthCost=27},
    {ReadyToUse=true,Room={ChosenRewardType="RoomMoneyDrop"},RewardPreviewIconIds={12}},
    {ReadyToUse=true,Room={ChosenRewardType="WeaponUpgrade"},RewardPreviewIconIds={14}}}
sample("|door|RoomMoneyDrop,,,0,|TrialUpgrade,,,1,27|WeaponUpgrade,,,0,")
MapState.OfferedExitDoors[3].Room.HideRewardPreview=true
sample("|door|Hidden,,,0,|RoomMoneyDrop,,,0,|TrialUpgrade,,,1,27")
hidden=true
sample("|none")
CurrentRun.CurrentRoom.Store={SpawnedStoreItems={{ObjectId=9},{ObjectId=10}}}
LootObjects={[9]={Name="ZeusUpgrade",ResourceCosts={Money=100}},[10]={Name="HermesUpgrade",ResourceCosts={Money=90,Other=1}}}
sample("|shop|gold,115|ZeusUpgrade,,,0,100,info/Object/9")
LootObjects[9].HealthCost=10
sample("|none")
LootObjects[9].HealthCost=nil
LootObjects[9].Purchased=true
sample("|none")
CurrentRun=nil
sample("|idle")
local function passthrough(...) return ... end
DamageHero = passthrough
DamageEnemy = function(unit, hit)
    if unit.Health then unit.Health, unit.HealthBuffer = 20,0 end
    return unit,hit
end
Heal = function(unit, args) unit.Health = math.min(unit.MaxHealth,unit.Health+args.amount); return nil,42,nil end
GetHeroMaxAvailableMana = function() return 75 end
WeaponSets={HeroPrimaryWeapons={"WeaponTorch"}}
CalculateDamageMultipliers=function(...)
    damageMultipliers=1.5
    return 3,nil,4
end
ManaDelta = function(change)
    CurrentRun.Hero.Mana = math.min(100, CurrentRun.Hero.Mana + change)
    return nil, change, nil
end
CurrentRun={Hero={Traits={}, Health=50, MaxHealth=100, Mana=80, MaxMana=100},
    DamageDealtByHeroRecord={}, CurrentRoom={Name="F_Combat04"}, RunDepthCache=4}
sample("|none")
local hero = CurrentRun.Hero
local hit = {AttackerTable=hero, DamageAmount=90, SourceProjectile="MassiveSlamBlast", IsCrit=true}
local _,saved = DamageEnemy({},hit)
assert(saved==hit and hit.DamageAmount==90)
DamageEnemy({},{AttackerTable={},DamageAmount=90})
local direct={AttackerTable=hero,DamageAmount=75,SourceWeapon="WeaponTorch",DistanceToAttackerSquared=200}
local a,b,c=CalculateDamageMultipliers(hero,{},nil,direct)
assert(a==3 and b==nil and c==4)
DamageEnemy({},direct)
DamageHero(hero,{DamageAmount=3})
DamageHero(hero,{DamageAmount=15,PureDamage=true})
DamageHero(hero,{DamageAmount=40,HealthProtected=true})
assert(select("#",ManaDelta(-30))==3)
local x,y,z = ManaDelta(80)
assert(x==nil and y==80 and z==nil)
sample("|none")
local stats=frames[#frames]
assert(stats:find("AttackBase/500") and stats:find("AttackClose/500"),stats)
assert(stats:find("Hits/20") and stats:find("Crits/10") and stats:find("BlastHits/10"), stats)
assert(stats:find("Wounds/10") and stats:find("Shave4/20") and stats:find("Shave1/10"),stats)
assert(stats:find(",75|none",1,true))
DamageHero(hero,{DamageAmount=999,OverkillAmount=938})
DamageEnemy({Health=40,HealthBuffer=10},{AttackerTable=hero,DamageAmount=30})
assert(select("#",Heal(hero,{amount=80}))==3)
sample("|none")
local after=frames[#frames]
assert(after:find("Overkill/9380") and after:find("Healed/500") and after:find("Shave4/20"))
assert(after:find("ArmorDamage/100") and after:find("EnemyHP/200"))
assert(stats:find("Spent/300") and stats:find("Gained/500"),stats)
CurrentRun=nil
sample("|idle")
local cards = dofile("observer/details.lua")
local r = {Hero={Traits={{Name="ApolloWeaponBoon",StackNum=2}},Elements={Air=3}}}
local boon,info = cards.offer(r,{Data={Name="ApolloWeaponBoon",Damage=42}}, {}, {StackNum=2}, "pom")
assert(boon=="ApolloWeaponBoon" and info==",info/Previous/2/Level/4/Damage/42000",info)
local name, pair = cards.offer(r,{Data={Name="Penalty",RemainingUses=3}},
    {ItemName="Reward",SecondaryItemName="Penalty",Type="TransformingTrait"}, {}, "boon")
assert(name=="Reward" and pair==",info/Curse/Penalty/Turns/3")
local _,element=cards.offer(r,{Data={Name="Test",ActivationRequirements={{Path={"Elements","Air"},Value=5}}}}, {}, {}, "boon")
assert(element==",info/Requires/5/Element/Air/Have/3")
assert(cards.counters({Traits={{Name="A",RemainingRooms=2}}}).Rooms_A==2)
before("Native observer passed")

local map={OfferedExitDoors={
    {ObjectId=1,ReadyToUse=true, Room={ChosenRewardType="Boon",ForceLootName="ZeusUpgrade"}},
    {ObjectId=2,ReadyToUse=true, Room={RewardPreviewOverride="ClockworkCountdown3"}}}}
local function masked() return true end
local function loc(q) return {X=300-q.Id*200,Y=0} end
assert(not cards.exits(r,map,masked,loc,false))
local rows=cards.exits(r,map,masked,loc,true)
assert(rows[1]:find("ClockworkCountdown3") and rows[2]:find("ZeusUpgrade"))
assert(rows[1]:find("X/9999900") and rows[2]:find("Revealed/1"))

local cage={ReadyToUse=true,RewardPreviewIconIds={5,6},Room={CageRewards={{RewardType="StackUpgrade"},{RewardType="Boon",ForceLootName="HeraUpgrade"}}}}
local doors=cards.exits(r,{OfferedExitDoors={cage}},function() return false end,loc,false)
assert(doors[1]=="StackUpgrade,,,0,,info/Extra2/HeraUpgrade")
