// KV_MacroSlot.js — Rotina ScriptPanel para slots contextuais (HISE 4.1.0)
namespace KV_MacroSlot
{
    inline function getStatusColor(status)
    {
        if (status == "proposto")
            return Colours.fromComponents(0.95, 0.65, 0.15, 1.0);
        if (status == "novo")
            return Colours.fromComponents(0.25, 0.78, 0.55, 1.0);
        return Colours.fromComponents(0.35, 0.65, 0.95, 1.0);
    }

    inline function draw(g, panel, slotData)
    {
        var w = panel.getWidth();
        var h = panel.getHeight();
        var active = (isDefined(slotData) && slotData != null && slotData.name != "");

        g.setColour(Colours.fromComponents(0.11, 0.12, 0.15, 1.0));
        g.fillRoundedRectangle([0, 0, w, h], 4.0);

        var accent = active ? getStatusColor(slotData.status) : Colours.fromComponents(0.25, 0.27, 0.32, 1.0);
        g.setColour(accent);
        g.fillRoundedRectangle([2, 3, 4, h - 6], 2.0);

        g.setFont("Arial", 11.0);
        var idxNum = (isDefined(slotData) && isDefined(slotData.slotNumber)) ? slotData.slotNumber : 1;
        g.setColour(Colours.fromComponents(0.65, 0.68, 0.75, 1.0));
        g.drawText("" + idxNum, [11, 0, 18, h], "left");

        var label = active ? slotData.name : "---";
        g.setColour(active ? Colours.fromComponents(0.95, 0.96, 0.98, 1.0) : Colours.fromComponents(0.45, 0.48, 0.54, 1.0));
        g.drawText(label, [30, 0, w - 115, h], "left");

        if (active && isDefined(slotData.ticket) && slotData.ticket != "")
        {
            g.setColour(Colours.fromComponents(0.22, 0.24, 0.30, 1.0));
            g.fillRoundedRectangle([w - 82, 5, 42, h - 10], 3.0);
            g.setColour(Colours.fromComponents(0.90, 0.85, 0.55, 1.0));
            g.setFont("Arial", 9.5);
            g.drawText(slotData.ticket, [w - 82, 0, 42, h], "centred");
        }

        if (active)
        {
            g.setColour(accent);
            g.fillRoundedRectangle([w - 36, 6, 30, h - 12], 3.0);
            g.setColour(Colours.fromComponents(0.08, 0.09, 0.11, 1.0));
            g.setFont("Arial", 9.0);
            g.drawText(slotData.status, [w - 36, 0, 30, h], "centred");
        }
    }
}
