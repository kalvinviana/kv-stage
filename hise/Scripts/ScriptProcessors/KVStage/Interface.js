include("KVInterface.js");
include("KVMotor.js");
include("KVSons.js");
include("KVNord.js");
include("KVEditar.js");
include("KVEditarSynth.js");
include("KVEditarPagina.js");
include("KVPresets.js");
include("KVProgramas.js");
include("KVListas.js");
include("KVTeclado.js");
include("KVSettings.js");
include("KVBoutique.js");
include("KVBoutiqueVisores.js");
include("KVBoutiqueSynth.js");
include("KVBoutiquePassos.js");
include("KVBoutiquePaginas.js");
include("KVBoutiqueTela.js");
function onNoteOn()
{
	// SEU TECLADO (SETTINGS): acerta a força antes de a nota chegar ao motor
	kvForcaNota();
}
function onNoteOff()
{
}
function onController()
{
	// rodas de pitch (128) e mod (1): so para a marca das rodas no painel
	kvWheelMidi(Message.getControllerNumber(), Message.getControllerValue());
}
function onTimer()
{
}
function onControl(number, value)
{
}
