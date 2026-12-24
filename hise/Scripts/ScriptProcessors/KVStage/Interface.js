include("KVInterface.js");
include("KVMotor.js");
include("KVBoutique.js");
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
