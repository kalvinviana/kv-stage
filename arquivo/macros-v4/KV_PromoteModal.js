// KV_PromoteModal.js — Modal UI-05 (Promover / Editar Macro do Stage)
namespace KV_PromoteModal
{
    reg isOpen = false;
    reg currentContext = "ANALOG";
    reg activeSlotIdx = 0;
    reg draftSlot = {};

    inline function cloneTargets(srcList)
    {
        var out = [];
        if (!isDefined(srcList) || srcList == null)
            return out;
        var i = 0;
        for (i = 0; i < srcList.length; i++)
        {
            var t = srcList[i];
            if (isDefined(t) && t != null)
            {
                out.push({
                    paramId:   isDefined(t.paramId)   ? t.paramId   : 0,
                    paramName: isDefined(t.paramName) ? t.paramName : "",
                    minNorm:   isDefined(t.minNorm)   ? t.minNorm   : 0.0,
                    maxNorm:   isDefined(t.maxNorm)   ? t.maxNorm   : 1.0,
                    curveId:   isDefined(t.curveId)   ? t.curveId   : 0,
                    active:    isDefined(t.active)    ? t.active    : true
                });
            }
        }
        return out;
    }

    inline function init(parentPanelId)
    {
        isOpen = false;
    }

    inline function openForExistingSlot(contextKey, slotIdx, slotData)
    {
        currentContext = contextKey;
        activeSlotIdx = slotIdx;
        var baseTargets = (isDefined(slotData) && slotData != null && isDefined(slotData.targets) && slotData.targets.length > 0)
            ? cloneTargets(slotData.targets)
            : ((isDefined(slotData) && slotData != null && isDefined(slotData.paramId) && slotData.paramId > 0)
                ? [{
                    paramId: slotData.paramId,
                    paramName: isDefined(slotData.paramName) ? slotData.paramName : "",
                    minNorm: 0.0,
                    maxNorm: 1.0,
                    curveId: isDefined(slotData.defaultCurve) ? slotData.defaultCurve : 0,
                    active: true
                }]
                : []);

        draftSlot = {
            slotNumber: slotIdx + 1,
            name: (isDefined(slotData) && slotData != null && isDefined(slotData.name)) ? slotData.name : "",
            status: (isDefined(slotData) && slotData != null && isDefined(slotData.status)) ? slotData.status : "existe",
            ticket: (isDefined(slotData) && slotData != null && isDefined(slotData.ticket)) ? slotData.ticket : "",
            targets: baseTargets
        };
        isOpen = true;
    }

    inline function openForPromote(contextKey, slotsArray)
    {
        var freeIdx = 0;
        if (isDefined(slotsArray) && slotsArray != null)
        {
            var i = 0;
            var found = false;
            for (i = 0; i < slotsArray.length; i++)
            {
                if (!found && (!isDefined(slotsArray[i]) || slotsArray[i].name == ""))
                {
                    freeIdx = i;
                    found = true;
                }
            }
        }
        openForExistingSlot(contextKey, freeIdx, { slotNumber: freeIdx + 1, name: "", status: "novo", ticket: "", targets: [] });
    }

    inline function applyChanges()
    {
        if (isDefined(MacroSidebarController))
        {
            var committed = {
                slotNumber: activeSlotIdx + 1,
                name:       draftSlot.name,
                status:     draftSlot.status,
                ticket:     draftSlot.ticket,
                targets:    cloneTargets(draftSlot.targets)
            };
            MacroSidebarController.commitSlotUpdate(currentContext, activeSlotIdx, committed);
        }
        isOpen = false;
    }

    inline function clearCurrentSlot()
    {
        if (isDefined(MacroSidebarController))
            MacroSidebarController.clearSlot(currentContext, activeSlotIdx);
        isOpen = false;
    }
}
