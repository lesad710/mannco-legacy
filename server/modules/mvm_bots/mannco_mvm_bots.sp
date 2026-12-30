#pragma semicolon 1
#include <sourcemod>
#include <sdktools>

#define PLUGIN_NAME "MannCo MvM Bots AI"
#define PLUGIN_VERSION "1.0.0"
#define PACK_CLASSES 4
#define SHIELD_DURATION 9.0
#define SHIELD_COOLDOWN 6.0
#define SHIELD_RAGE_PER_TICK 3.0
#define SCOUT_TICK_INTERVAL 0.25

native bool:TF2Attrib_SetByName(iEntity, const String:strAttrib[], Float:flValue);
native TF2Attrib_GetByName(iEntity, const String:strAttrib[]);
native Float:TF2Attrib_GetValue(pAttrib);

new Handle:g_hCvarEnabled = INVALID_HANDLE;
new Handle:g_hCvarDebug = INVALID_HANDLE;
new Handle:g_hCreateShield = INVALID_HANDLE;
new Handle:g_hDistributePack = INVALID_HANDLE;
new bool:g_bEnabled = true;
new bool:g_bDebug = false;
new bool:g_bMvM = false;

new g_iClass[MAXPLAYERS + 1];
new g_iUpgradedClass[MAXPLAYERS + 1];
new bool:g_bItemsUpgraded[MAXPLAYERS + 1];
new Float:g_fNextShield[MAXPLAYERS + 1];
new Float:g_fShieldEnd[MAXPLAYERS + 1];
new Float:g_fNextScout[MAXPLAYERS + 1];
new bool:g_bWarnedAttrib = false;
new Float:g_fNextModeCheck = 0.0;

public Plugin:myinfo =
{
    name = PLUGIN_NAME,
    author = "MannCo Legacy",
    description = "MvM AI for lobby bots: upgrades, Scout money collection, Medic projectile shield",
    version = PLUGIN_VERSION,
    url = "https://mannco.lesad710.duckdns.org"
};

public OnPluginStart()
{
    g_hCvarEnabled = CreateConVar("mcl_mvm_bots_enabled", "1", "Enable MvM bot AI (upgrades, Scout money, Medic shield)", FCVAR_PLUGIN, true, 0.0, true, 1.0);
    g_hCvarDebug = CreateConVar("mcl_mvm_bots_debug", "0", "Debug logging for MvM bot AI", FCVAR_PLUGIN, true, 0.0, true, 1.0);
    HookConVarChange(g_hCvarEnabled, OnCvarChanged);
    HookConVarChange(g_hCvarDebug, OnCvarChanged);
    g_bEnabled = GetConVarBool(g_hCvarEnabled);
    g_bDebug = GetConVarBool(g_hCvarDebug);

    HookEvent("player_spawn", Event_PlayerSpawn, EventHookMode_Post);
    HookEvent("post_inventory_application", Event_PostInventory, EventHookMode_Post);
    HookEvent("player_death", Event_PlayerDeath, EventHookMode_Post);
    HookEvent("player_team", Event_PlayerTeam, EventHookMode_Post);
    HookEvent("teamplay_round_start", Event_RoundStart, EventHookMode_Post);
    HookEvent("mvm_mission_update", Event_MissionUpdate, EventHookMode_Post);

    RegServerCmd("mvm_bots_status", CmdStatus);
    RegServerCmd("mvm_bots_test_shield", CmdTestShield);
    RegServerCmd("mvm_bots_test_upgrades", CmdTestUpgrades);
    RegServerCmd("mvm_bots_spawn_pack", CmdSpawnPack);

    StartPrepSDKCall(SDKCall_Entity);
    PrepSDKCall_SetSignature(SDKLibrary_Server, "@_ZN14CWeaponMedigun19CreateMedigunShieldEv", 0);
    g_hCreateShield = EndPrepSDKCall();
    if (g_hCreateShield == INVALID_HANDLE)
    {
        LogError("[MVM-BOTS] Could not resolve CWeaponMedigun::CreateMedigunShield");
    }

    StartPrepSDKCall(SDKCall_Entity);
    PrepSDKCall_SetSignature(SDKLibrary_Server, "@_ZN13CCurrencyPack13DistributedByEP11CBasePlayer", 0);
    PrepSDKCall_AddParameter(SDKType_CBasePlayer, SDKPass_Pointer);
    g_hDistributePack = EndPrepSDKCall();
    if (g_hDistributePack == INVALID_HANDLE)
    {
        LogError("[MVM-BOTS] Could not resolve CCurrencyPack::DistributedBy");
    }

    CreateTimer(0.25, Timer_Tick, _, TIMER_REPEAT);
    LogMessage("[MVM-BOTS] loaded (shield=%d pack=%d)", g_hCreateShield != INVALID_HANDLE, g_hDistributePack != INVALID_HANDLE);
}

public OnMapStart()
{
    for (new i = 0; i <= MAXPLAYERS; i++)
    {
        g_iClass[i] = 0;
        g_iUpgradedClass[i] = 0;
        g_bItemsUpgraded[i] = false;
        g_fNextShield[i] = 0.0;
        g_fShieldEnd[i] = 0.0;
        g_fNextScout[i] = 0.0;
    }
    g_bMvM = false;
    g_fNextModeCheck = 0.0;
    g_bWarnedAttrib = false;
}

public OnClientDisconnect(client)
{
    g_iClass[client] = 0;
    g_iUpgradedClass[client] = 0;
    g_bItemsUpgraded[client] = false;
    g_fNextShield[client] = 0.0;
    g_fShieldEnd[client] = 0.0;
    g_fNextScout[client] = 0.0;
}

public OnCvarChanged(Handle:convar, const String:oldValue[], const String:newValue[])
{
    g_bEnabled = GetConVarBool(g_hCvarEnabled);
    g_bDebug = GetConVarBool(g_hCvarDebug);
}

public Event_PlayerSpawn(Handle:event, const String:name[], bool:dontBroadcast)
{
    new client = GetClientOfUserId(GetEventInt(event, "userid"));
    if (client > 0 && client <= MaxClients)
    {
        g_bItemsUpgraded[client] = false;
        g_iClass[client] = 0;
    }
}

public Event_PostInventory(Handle:event, const String:name[], bool:dontBroadcast)
{
    new client = GetClientOfUserId(GetEventInt(event, "userid"));
    if (client > 0 && client <= MaxClients)
    {
        g_bItemsUpgraded[client] = false;
    }
}

public Event_PlayerDeath(Handle:event, const String:name[], bool:dontBroadcast)
{
    new client = GetClientOfUserId(GetEventInt(event, "userid"));
    if (client > 0 && client <= MaxClients)
    {
        g_bItemsUpgraded[client] = false;
    }
}

public Event_PlayerTeam(Handle:event, const String:name[], bool:dontBroadcast)
{
    new client = GetClientOfUserId(GetEventInt(event, "userid"));
    if (client > 0 && client <= MaxClients)
    {
        g_bItemsUpgraded[client] = false;
    }
}

public Event_RoundStart(Handle:event, const String:name[], bool:dontBroadcast)
{
    if (!g_bMvM) return;
    // A new MvM wave begins: re-apply purchases so bots look and fight like upgraded players.
    new bool:hasBot = false;
    for (new i = 1; i <= MaxClients; i++)
    {
        if (IsClientInGame(i) && IsFakeClient(i) && GetClientTeam(i) == 2)
        {
            g_bItemsUpgraded[i] = false;
            hasBot = true;
        }
    }
    if (hasBot)
    {
        new humans = 0;
        for (new i = 1; i <= MaxClients; i++)
        {
            if (IsClientInGame(i) && !IsFakeClient(i))
            {
                humans++;
            }
        }
        if (humans > 0)
        {
            PrintToChatAll("[MannCo] Боты закупили апгрейды к волне.");
        }
        if (g_bDebug)
        {
            LogMessage("[MVM-BOTS] wave start: queued upgrade refresh for bots");
        }
    }
}

public Event_MissionUpdate(Handle:event, const String:name[], bool:dontBroadcast)
{
    if (g_bDebug)
    {
        decl String:s[64];
        GetEventString(event, "round_state", s, sizeof(s));
        LogMessage("[MVM-BOTS] mission_update round_state=%s", s);
    }
}

public Action:Timer_Tick(Handle:timer)
{
    if (!g_bEnabled) return Plugin_Continue;
    new Float:now = GetGameTime();
    if (now >= g_fNextModeCheck)
    {
        g_fNextModeCheck = now + 2.0;
        g_bMvM = IsMvM();
    }
    if (!g_bMvM) return Plugin_Continue;

    for (new client = 1; client <= MaxClients; client++)
    {
        if (!IsClientInGame(client) || !IsFakeClient(client)) continue;
        if (GetClientTeam(client) != 2) continue;
        new cls = GetEntProp(client, Prop_Send, "m_iClass");
        if (cls < 1 || cls > 9) continue;
        g_iClass[client] = cls;

        if (!IsPlayerAlive(client))
        {
            g_bItemsUpgraded[client] = false;
            continue;
        }

        if (g_iUpgradedClass[client] != cls)
        {
            // Class changed (or first life): apply player-level upgrades.
            ApplyPlayerUpgrades(client, cls);
            g_iUpgradedClass[client] = cls;
        }

        if (!g_bItemsUpgraded[client])
        {
            if (ApplyWeaponUpgrades(client, cls))
            {
                g_bItemsUpgraded[client] = true;
                if (g_bDebug)
                {
                    LogMessage("[MVM-BOTS] upgrades applied to %N (class %d)", client, cls);
                }
            }
        }

        if (cls == 1 && now >= g_fNextScout[client])
        {
            g_fNextScout[client] = now + SCOUT_TICK_INTERVAL;
            ScoutCollectMoney(client);
        }
        else if (cls == 5)
        {
            ManageMedicShield(client, now);
        }
    }
    return Plugin_Continue;
}

stock bool:IsMvM()
{
    if (GameRules_GetProp("m_bPlayingMannVsMachine", 1) != 0)
    {
        return true;
    }
    decl String:map[64];
    GetCurrentMap(map, sizeof(map));
    return (StrContains(map, "mvm_", false) == 0);
}

stock ApplyPlayerUpgrades(client, cls)
{
    new Float:extraHealth = 250.0;
    if (cls == 6) extraHealth = 400.0;
    else if (cls == 5 || cls == 7 || cls == 9) extraHealth = 300.0;
    else if (cls == 2 || cls == 8) extraHealth = 200.0;

    TF2Attrib_SetByName(client, "max health additive bonus", extraHealth);
    TF2Attrib_SetByName(client, "dmg taken from bullets reduced", -0.4);
    TF2Attrib_SetByName(client, "dmg taken from blast reduced", -0.4);
    TF2Attrib_SetByName(client, "dmg taken from fire reduced", -0.5);
    TF2Attrib_SetByName(client, "dmg taken from crit reduced", -0.45);
    TF2Attrib_SetByName(client, "move speed bonus", 0.15);
    TF2Attrib_SetByName(client, "health regen", 10.0);

    if (cls == 9)
    {
        TF2Attrib_SetByName(client, "metal regen", 15.0);
    }
    if (g_bDebug)
    {
        new maxhp = GetEntProp(client, Prop_Data, "m_iMaxHealth");
        LogMessage("[MVM-BOTS] player upgrades %N: extrahp=%.0f maxhealth=%d", client, extraHealth, maxhp);
    }
}

stock bool:ApplyWeaponUpgrades(client, cls)
{
    new bool:any = false;
    for (new slot = 0; slot < 3; slot++)
    {
        new w = GetPlayerWeaponSlot(client, slot);
        if (w <= 0 || !IsValidEntity(w)) continue;
        any = true;

        if (cls == 5 && slot == 0)
        {
            // Medic: enable Projectile Shield rage generation and stronger healing.
            if (!TF2Attrib_SetByName(w, "generate rage on heal", 2.0) && g_bDebug && !g_bWarnedAttrib)
            {
                g_bWarnedAttrib = true;
                LogError("[MVM-BOTS] attribute generate rage on heal was rejected");
            }
            TF2Attrib_SetByName(w, "heal rate bonus", 0.75);
            TF2Attrib_SetByName(w, "healing mastery", 2.0);
            TF2Attrib_SetByName(w, "ubercharge rate bonus", 0.75);
            continue;
        }

        new Float:dmg = 1.0;
        if (cls == 6) dmg = 0.9;
        if (cls == 4 || cls == 8) dmg = 1.2;
        TF2Attrib_SetByName(w, "damage bonus", dmg);
        TF2Attrib_SetByName(w, "fire rate bonus", -0.3);
        TF2Attrib_SetByName(w, "faster reload rate", -0.3);

        if (slot == 0)
        {
            TF2Attrib_SetByName(w, "clip size bonus upgrade", 1.5);
            TF2Attrib_SetByName(w, "maxammo primary increased", 1.0);
        }
        else if (slot == 1)
        {
            TF2Attrib_SetByName(w, "maxammo secondary increased", 1.0);
            if (cls == 1 || cls == 8)
            {
                TF2Attrib_SetByName(w, "clip size bonus upgrade", 1.0);
            }
        }

        if (cls == 7)
        {
            TF2Attrib_SetByName(w, "airblast pushback scale", 0.75);
        }
        if (cls == 9)
        {
            TF2Attrib_SetByName(w, "engy building health bonus", 2.0);
            TF2Attrib_SetByName(w, "engy sentry fire rate increased", -0.5);
            TF2Attrib_SetByName(w, "maxammo metal increased", 2.0);
        }
    }
    return any;
}

stock ScoutCollectMoney(client)
{
    new Float:pos[3];
    GetClientAbsOrigin(client, pos);

    static const String:packs[PACK_CLASSES][] = {
        "item_currencypack_small",
        "item_currencypack_medium",
        "item_currencypack_large",
        "item_currencypack_custom"
    };
    new best = -1;
    new Float:bestDist = 999999.0;
    new Float:bestPos[3];
    new Float:ppos[3];

    for (new k = 0; k < PACK_CLASSES; k++)
    {
        new ent = -1;
        while ((ent = FindEntityByClassname(ent, packs[k])) != -1)
        {
            if (!IsValidEntity(ent)) continue;
            if (GetEntProp(ent, Prop_Send, "m_bDistributed") != 0) continue;
            GetEntPropVector(ent, Prop_Send, "m_vecOrigin", ppos);
            new Float:d = GetVectorDistance(pos, ppos);
            if (d < bestDist)
            {
                bestDist = d;
                best = ent;
                bestPos[0] = ppos[0];
                bestPos[1] = ppos[1];
                bestPos[2] = ppos[2];
            }
        }
    }
    if (best <= 0) return;

    if (bestDist > 35.0)
    {
        TeleportEntity(client, bestPos, NULL_VECTOR, Float:{0.0, 0.0, 0.0});
    }
    if (g_hDistributePack != INVALID_HANDLE)
    {
        SDKCall(g_hDistributePack, best, client);
        CreateTimer(0.4, Timer_KillPack, best);
        if (g_bDebug)
        {
            LogMessage("[MVM-BOTS] scout %N collected money pack %d", client, best);
        }
    }
}

public Action:Timer_KillPack(Handle:timer, any:ent)
{
    if (ent > 0 && IsValidEntity(ent))
    {
        decl String:cls[64];
        GetEntityClassname(ent, cls, sizeof(cls));
        if (StrContains(cls, "item_currencypack_", false) == 0 && GetEntProp(ent, Prop_Send, "m_bDistributed") != 0)
        {
            AcceptEntityInput(ent, "Kill");
        }
    }
    return Plugin_Stop;
}

stock FindShieldFor(client)
{
    new ent = -1;
    while ((ent = FindEntityByClassname(ent, "entity_medigun_shield")) != -1)
    {
        if (!IsValidEntity(ent)) continue;
        if (GetEntPropEnt(ent, Prop_Send, "m_hOwnerEntity") == client)
        {
            return ent;
        }
    }
    return -1;
}

stock AimAtNearestEnemy(client)
{
    new Float:pos[3];
    GetClientAbsOrigin(client, pos);
    new best = -1;
    new Float:bestDist = 999999.0;
    new Float:epos[3];
    for (new i = 1; i <= MaxClients; i++)
    {
        if (!IsClientInGame(i) || !IsPlayerAlive(i)) continue;
        if (GetClientTeam(i) != 3) continue;
        GetClientAbsOrigin(i, epos);
        new Float:d = GetVectorDistance(pos, epos);
        if (d < bestDist)
        {
            bestDist = d;
            best = i;
        }
    }
    if (best <= 0) return;
    GetClientAbsOrigin(best, epos);
    new Float:eye[3], Float:target[3];
    eye[0] = pos[0]; eye[1] = pos[1]; eye[2] = pos[2] + 64.0;
    target[0] = epos[0]; target[1] = epos[1]; target[2] = epos[2] + 40.0;
    new Float:dir[3];
    dir[0] = target[0] - eye[0];
    dir[1] = target[1] - eye[1];
    dir[2] = target[2] - eye[2];
    new Float:ang[3];
    GetVectorAngles(dir, ang);
    ang[0] = 0.0;
    TeleportEntity(client, NULL_VECTOR, ang, NULL_VECTOR);
}

stock ManageMedicShield(client, Float:now)
{
    if (g_hCreateShield == INVALID_HANDLE) return;
    new medigun = GetPlayerWeaponSlot(client, 0);
    if (medigun <= 0 || !IsValidEntity(medigun)) return;

    new shield = FindShieldFor(client);
    if (shield > 0)
    {
        if (g_fShieldEnd[client] == 0.0)
        {
            g_fShieldEnd[client] = now + SHIELD_DURATION;
        }
        if (now >= g_fShieldEnd[client])
        {
            AcceptEntityInput(shield, "Kill");
            SetEntProp(client, Prop_Send, "m_bRageDraining", 0);
            SetEntPropFloat(client, Prop_Send, "m_flRageMeter", 0.0);
            g_fShieldEnd[client] = 0.0;
            g_fNextShield[client] = now + SHIELD_COOLDOWN;
            if (g_bDebug)
            {
                LogMessage("[MVM-BOTS] medic %N shield expired", client);
            }
        }
        return;
    }
    if (g_fShieldEnd[client] > 0.0)
    {
        g_fShieldEnd[client] = 0.0;
    }
    if (now < g_fNextShield[client]) return;

    new Float:rage = GetEntPropFloat(client, Prop_Send, "m_flRageMeter");
    if (rage < 99.0)
    {
        rage += SHIELD_RAGE_PER_TICK;
        if (rage > 100.0) rage = 100.0;
        SetEntPropFloat(client, Prop_Send, "m_flRageMeter", rage);
        return;
    }

    AimAtNearestEnemy(client);
    SetEntProp(client, Prop_Send, "m_bRageDraining", 0);
    SetEntPropFloat(client, Prop_Send, "m_flRageMeter", 100.0);
    SDKCall(g_hCreateShield, medigun);
    shield = FindShieldFor(client);
    if (shield > 0)
    {
        g_fShieldEnd[client] = now + SHIELD_DURATION;
        g_fNextShield[client] = now + SHIELD_DURATION + SHIELD_COOLDOWN;
        LogMessage("[MVM-BOTS] medic %N deployed projectile shield (entity %d)", client, shield);
    }
    else
    {
        g_fNextShield[client] = now + 0.5;
        if (g_bDebug)
        {
            LogMessage("[MVM-BOTS] medic %N shield deploy failed (rage=%.1f, medigun=%d)", client, rage, medigun);
        }
    }
}

public Action:CmdTestShield(args)
{
    for (new i = 1; i <= MaxClients; i++)
    {
        if (IsClientInGame(i) && IsFakeClient(i) && IsPlayerAlive(i) && GetEntProp(i, Prop_Send, "m_iClass") == 5)
        {
            new existing = FindShieldFor(i);
            if (existing > 0)
            {
                AcceptEntityInput(existing, "Kill");
            }
            g_fShieldEnd[i] = 0.0;
            g_fNextShield[i] = 0.0;
            SetEntProp(i, Prop_Send, "m_bRageDraining", 0);
            SetEntPropFloat(i, Prop_Send, "m_flRageMeter", 100.0);
            ManageMedicShield(i, GetGameTime());
        }
    }
    return Plugin_Handled;
}

public Action:CmdSpawnPack(args)
{
    new target = -1;
    for (new i = 1; i <= MaxClients; i++)
    {
        if (IsClientInGame(i) && IsFakeClient(i) && IsPlayerAlive(i) && GetClientTeam(i) == 2 && GetEntProp(i, Prop_Send, "m_iClass") == 1)
        {
            target = i;
            break;
        }
    }
    if (target <= 0)
    {
        LogMessage("[MVM-BOTS] spawn_pack: no alive scout bot");
        return Plugin_Handled;
    }
    new Float:pos[3];
    GetClientAbsOrigin(target, pos);
    pos[0] += 80.0;
    pos[2] += 20.0;
    new ent = CreateEntityByName("item_currencypack_small");
    if (ent <= 0)
    {
        LogMessage("[MVM-BOTS] spawn_pack: CreateEntityByName failed");
        return Plugin_Handled;
    }
    DispatchSpawn(ent);
    TeleportEntity(ent, pos, NULL_VECTOR, NULL_VECTOR);
    LogMessage("[MVM-BOTS] spawn_pack: created pack %d near %N at (%.0f,%.0f,%.0f)", ent, target, pos[0], pos[1], pos[2]);
    return Plugin_Handled;
}

public Action:CmdTestUpgrades(args)
{
    for (new i = 1; i <= MaxClients; i++)
    {
        if (IsClientInGame(i) && IsFakeClient(i) && GetClientTeam(i) == 2)
        {
            new cls = GetEntProp(i, Prop_Send, "m_iClass");
            if (cls >= 1 && cls <= 9)
            {
                ApplyPlayerUpgrades(i, cls);
                new bool:ok = ApplyWeaponUpgrades(i, cls);
                LogMessage("[MVM-BOTS] test upgrades %N class=%d weapons=%d", i, cls, ok);
            }
        }
    }
    return Plugin_Handled;
}

public Action:CmdStatus(args)
{
    LogMessage("[MVM-BOTS] status: mvm=%d roundstate=%d enabled=%d debug=%d", g_bMvM, GameRules_GetProp("m_iRoundState"), g_bEnabled, g_bDebug);
    for (new i = 1; i <= MaxClients; i++)
    {
        if (!IsClientInGame(i) || !IsFakeClient(i)) continue;
        if (GetClientTeam(i) != 2) continue;
        new cls = GetEntProp(i, Prop_Send, "m_iClass");
        new w = GetPlayerWeaponSlot(i, 0);
        new Float:rage = GetEntPropFloat(i, Prop_Send, "m_flRageMeter");
        new drain = GetEntProp(i, Prop_Send, "m_bRageDraining");
        new Float:maxhp = float(GetEntProp(i, Prop_Data, "m_iMaxHealth"));
        new Float:pos[3];
        GetClientAbsOrigin(i, pos);
        LogMessage("[MVM-BOTS] client %d %N team=%d class=%d alive=%d weapon0=%d hp=%.0f/%.0f rage=%.1f drain=%d shield=%d pos=(%.0f,%.0f,%.0f) upg=%d",
            i, i, GetClientTeam(i), cls, IsPlayerAlive(i), w, float(GetClientHealth(i)), maxhp, rage, drain, FindShieldFor(i), pos[0], pos[1], pos[2], g_bItemsUpgraded[i]);
        if (w > 0 && IsValidEntity(w))
        {
            new a = TF2Attrib_GetByName(w, "damage bonus");
            new Float:v = (a != 0) ? TF2Attrib_GetValue(a) : 0.0;
            LogMessage("[MVM-BOTS]   weapon %d damage bonus attr=%d val=%.2f", w, a, v);
        }
    }
    new count = 0;
    new ent = -1;
    while ((ent = FindEntityByClassname(ent, "item_currencypack_small")) != -1) count++;
    ent = -1;
    while ((ent = FindEntityByClassname(ent, "item_currencypack_medium")) != -1) count++;
    ent = -1;
    while ((ent = FindEntityByClassname(ent, "item_currencypack_large")) != -1) count++;
    ent = -1;
    while ((ent = FindEntityByClassname(ent, "item_currencypack_custom")) != -1) count++;
    new shields = 0;
    ent = -1;
    while ((ent = FindEntityByClassname(ent, "entity_medigun_shield")) != -1) shields++;
    LogMessage("[MVM-BOTS] currency packs on map=%d shields=%d", count, shields);
    return Plugin_Handled;
}
