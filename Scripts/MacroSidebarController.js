// MacroSidebarController.js — Controlador dos 8 Slots Contextuais (HISE 4.1.0)
namespace MacroSidebarController
{
    const var MAX_SLOTS = 8;
    const var rawConfig = Engine.loadFromJSON("contextual_macros.json");

    reg activeContext = "ANALOG";
    reg contextStore  = {};
    reg slotPanels    = [];

    inline function init(parentPanelId, xPos, yStart)
    {
        var keys = ["ANALOG", "FM_4_OP", "WAVETBL", "PIANO", "ORGAN", "EFFECTS"];
        var k = 0;
        for (k = 0; k < keys.length; k++)
        {
            var key = keys[k];
            var list = [];
            var src = (isDefined(rawConfig.contexts) && isDefined(rawConfig.contexts[key])) ? rawConfig.contexts[key] : [];
            var i = 0;
            for (i = 0; i < MAX_SLOTS; i++)
            {
                if (i < src.length && isDefined(src[i]) && src[i] != null)
                {
                    var item = src[i];
                    list.push({
                        slotNumber: i + 1,
                        name:         isDefined(item.name)         ? item.name         : "",
                        paramId:      isDefined(item.paramId)      ? item.paramId      : 0,
                        paramName:    isDefined(item.paramName)    ? item.paramName    : "",
                        defaultCurve: isDefined(item.defaultCurve) ? item.defaultCurve : 0,
                        status:       isDefined(item.status)       ? item.status       : "existe",
                        ticket:       isDefined(item.ticket)       ? item.ticket       : "",
                        targets:      isDefined(item.targets)      ? item.targets      : []
                    });
                }
                else
                {
                    list.push({
                        slotNumber: i + 1,
                        name: "",
                        paramId: 0,
                        paramName: "",
                        defaultCurve: 0,
                        status: "existe",
                        ticket: "",
                        targets: []
                    });
                }
            }
            contextStore[key] = list;
        }

        slotPanels = [];
        var s = 0;
        for (s = 0; s < MAX_SLOTS; s++)
        {
            var pnl = Content.addPanel("pnlMacroSlot_" + s, xPos, yStart + s * 30);
            pnl.set("parentComponent", parentPanelId);
            pnl.set("width", 280);
            pnl.set("height", 26);
            pnl.set("allowCallbacks", "Clicks Only");
            pnl.data.slotIndex = s;

            pnl.setPaintRoutine(function(g)
            {
                var idx = this.data.slotIndex;
                var slots = contextStore[activeContext];
                var st = (isDefined(slots) && idx < slots.length) ? slots[idx] : null;
                KV_MacroSlot.draw(g, this, st);
            });

            pnl.setMouseCallback(function(event)
            {
                if (event.clicked)
                {
                    var idx = this.data.slotIndex;
                    var slots = contextStore[activeContext];
                    var st = (isDefined(slots) && idx < slots.length) ? slots[idx] : null;
                    if (isDefined(KV_PromoteModal))
                        KV_PromoteModal.openForExistingSlot(activeContext, idx, st);
                }
            });

            slotPanels.push(pnl);
        }

        setContext("ANALOG");
    }

    inline function setContext(contextKey)
    {
        if (!isDefined(contextStore[contextKey]))
            contextStore[contextKey] = [];

        activeContext = contextKey;
        syncContextBindingsToRust();
        repaintAllSlots();
    }

    inline function getActiveContext()
    {
        return activeContext;
    }

    inline function getActiveSlots()
    {
        return contextStore[activeContext];
    }

    inline function syncContextBindingsToRust()
    {
        if (!isDefined(KVEngineFFI))
            return;

        var slots = contextStore[activeContext];
        var i = 0;
        for (i = 0; i < MAX_SLOTS; i++)
        {
            var st = slots[i];
            if (isDefined(st) && st != null && st.name != "")
            {
                if (isDefined(st.targets) && st.targets.length > 0)
                {
                    var t = 0;
                    for (t = 0; t < st.targets.length; t++)
                    {
                        var tgt = st.targets[t];
                        KVEngineFFI.bindMacroTarget(i, t, tgt.paramId, tgt.minNorm, tgt.maxNorm, tgt.curveId, tgt.active);
                        if (tgt.active && tgt.paramId > 0)
                            KVEngineFFI.setParamTier(tgt.paramId, 0);
                    }
                }
                else if (st.paramId > 0)
                {
                    KVEngineFFI.bindMacroTarget(i, 0, st.paramId, 0.0, 1.0, st.defaultCurve, true);
                    KVEngineFFI.setParamTier(st.paramId, 0);
                    KVEngineFFI.bindMacroTarget(i, 1, 0, 0.0, 1.0, 0, false);
                    KVEngineFFI.bindMacroTarget(i, 2, 0, 0.0, 1.0, 0, false);
                    KVEngineFFI.bindMacroTarget(i, 3, 0, 0.0, 1.0, 0, false);
                }
            }
            else
            {
                var u = 0;
                for (u = 0; u < 4; u++)
                    KVEngineFFI.bindMacroTarget(i, u, 0, 0.0, 1.0, 0, false);
            }
        }
    }

    inline function commitSlotUpdate(contextKey, slotIdx, updatedSlot)
    {
        if (!isDefined(contextStore[contextKey]))
            return;

        contextStore[contextKey][slotIdx] = {
            slotNumber:   slotIdx + 1,
            name:         updatedSlot.name,
            paramId:      (updatedSlot.targets.length > 0) ? updatedSlot.targets[0].paramId : 0,
            paramName:    (updatedSlot.targets.length > 0) ? updatedSlot.targets[0].paramName : "",
            defaultCurve: (updatedSlot.targets.length > 0) ? updatedSlot.targets[0].curveId : 0,
            status:       updatedSlot.status,
            ticket:       updatedSlot.ticket,
            targets:      updatedSlot.targets
        };

        repaintAllSlots();
    }

    inline function clearSlot(contextKey, slotIdx)
    {
        if (!isDefined(contextStore[contextKey]))
            return;

        contextStore[contextKey][slotIdx] = {
            slotNumber: slotIdx + 1,
            name: "",
            paramId: 0,
            paramName: "",
            defaultCurve: 0,
            status: "existe",
            ticket: "",
            targets: []
        };

        repaintAllSlots();
    }

    inline function repaintAllSlots()
    {
        var i = 0;
        for (i = 0; i < slotPanels.length; i++)
            slotPanels[i].repaint();
    }
}
