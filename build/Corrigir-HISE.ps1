<#
KV Stage - corrige no codigo do HISE do PC cinco defeitos que aparecem no KVStage.exe:
  1. O X da janela nao fechava o programa quando o audio estava parado.
  2. Com o driver de audio ocupado, o programa abria mudo e preso num aviso ("could not be opened").
  3. Ao maximizar, a tela ficava no canto; ao restaurar, saia cortada.
  4. Ao trocar de tela, pedacos da tela anterior ficavam um instante e depois saiam.
  5. Pecas do STAGE (as luzes dos faders) apareciam por cima do EDITAR, do SETTINGS e da BOUTIQUE.

Como rodar (o Atualizar-KV.ps1 ja roda este script sozinho):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Corrigir-HISE.ps1

Opcoes:
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)
  -Desfazer     volta os arquivos do HISE como eram

O X: no Windows, o HISE 4.1.0 so fecha o programa depois que o audio baixa as notas, e quem faz isso
e a propria rotina de audio. Se a placa parou, a rotina nao roda mais e o X nao faz nada. Agora ele
espera no maximo 0,7 s. Um segundo clique no X fecha na hora.
O driver ocupado: se o driver guardado (o ASIO da UR22) nao abrir, o programa abre pelo Windows Audio,
primeiro na UR22, depois na saida padrao do Windows e nas outras. O aviso que prendia a abertura saiu:
quem avisa e o proprio KV Stage, na tela.

A janela: o HISE so mudava a janela pelo zoom, nunca o zoom pela janela. Agora, quando o Windows muda o
tamanho dela (maximizar, restaurar), a tela cresce ou encolhe ate caber e fica no centro.

A troca de tela: as pecas mudavam numa batida do relogio e o desenho de cada painel chegava em outra. Agora
tudo espera a linha dos scripts terminar (no maximo 0,15 s) e aparece de uma vez.

A ordem das janelas: o pedido de ficar na frente (setZLevel) se perdia, porque vinha antes de a tela existir.
Agora ele e guardado e vale quando a tela e montada.

Muda doze arquivos em hise410\hi_core, hise410\hi_frontend e hise410\hi_scripting. Nao precisa compilar o HISE de novo: o codigo dele entra no
KVStage.exe quando voce exporta. O original de cada um fica guardado ao lado, com .original no nome.
Sai com 0 se os arquivos estao certos (corrigidos agora ou antes) e com 1 se algum nao deu.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Desfazer
)

$ErrorActionPreference = 'Stop'
$latin1 = [Text.Encoding]::GetEncoding(28591)   # le e grava os mesmos bytes, sem trocar acentos

$correcoes = @(
    @{
        Nome    = 'X da janela'
        Arquivo = 'hise410/hi_core/hi_core/KillStateHandler.cpp'
        Marca   = 'KV Stage: fechar no X sem audio'
        Antes   = @'
	if (allowGracefulExit())
	{
		currentState = State::ShutdownSignalReceived;
	}
'@
        Depois  = @'
	// KV Stage: fechar no X sem audio (build/Corrigir-HISE.ps1). Quem termina o fechamento e a
	// rotina de audio; com a placa parada ela nao roda, entao depois de 0,7 s fecha assim mesmo.
	if (allowGracefulExit() && !hasRequestedQuit())
	{
		currentState = State::ShutdownSignalReceived;
		Timer::callAfterDelay(700, []() { JUCEApplication::quit(); });
	}
'@
    },
    @{
        Nome    = 'driver ocupado na abertura'
        Arquivo = 'hise410/hi_core/hi_core/StandaloneProcessor.cpp'
        Marca   = 'KV Stage: driver ocupado'
        Antes   = @'
	callback->setProcessor(dynamic_cast<AudioProcessor*>(this));
'@
        Depois  = @'
	// KV Stage: driver ocupado (build/Corrigir-HISE.ps1). Se o driver guardado nao abriu, usa o do
	// Windows, que divide a placa com os outros programas: primeiro a UR22, depois a saida padrao e
	// as outras. Nao guarda a troca (false): na proxima abertura tenta o driver guardado de novo.
	for (const String tipo : { "Windows Audio", "DirectSound" })
	{
		if (deviceManager->getCurrentAudioDevice() != nullptr)
			break;

		deviceManager->setCurrentAudioDeviceType(tipo, false);

		auto* driverDoWindows = deviceManager->getCurrentDeviceTypeObject();

		if (driverDoWindows == nullptr || driverDoWindows->getTypeName() != tipo)
			continue;

		const StringArray nomes = driverDoWindows->getDeviceNames(false);
		StringArray ordem;

		for (const auto& nome : nomes)
			if (nome.containsIgnoreCase("ur22") || nome.containsIgnoreCase("steinberg") || nome.containsIgnoreCase("yamaha"))
				ordem.add(nome);

		ordem.addIfNotAlreadyThere(nomes[driverDoWindows->getDefaultDeviceIndex(false)]);

		for (const auto& nome : nomes)
			ordem.addIfNotAlreadyThere(nome);

		for (const auto& nome : ordem)
		{
			AudioDeviceManager::AudioDeviceSetup placa;
			placa.outputDeviceName = nome;
			placa.sampleRate = 48000.0;
			placa.bufferSize = 480;

			if (nome.isNotEmpty() && deviceManager->setAudioDeviceSetup(placa, false).isEmpty()
				&& deviceManager->getCurrentAudioDevice() != nullptr)
				break;
		}
	}

	callback->setProcessor(dynamic_cast<AudioProcessor*>(this));
'@
    },
    @{
        Nome    = 'aviso que prendia a abertura'
        Arquivo = 'hise410/hi_core/hi_components/plugin_components/StandalonePopupComponents.cpp'
        Marca   = 'KV Stage: sem aviso preso'
        Antes   = @'
            String message = "The Audio driver " + deviceSelector->getText() + " could not be opened.";
            
#if !HISE_IOS
			PresetHandler::showMessageWindow("Audio Driver Initialisation Error", message, PresetHandler::IconType::Error);
#endif
            
            driver->deviceManager->initialiseWithDefaultDevices(0, 2);
            
            if(!loopProtection)
            {
                loopProtection=true;
                rebuildMenus(true, true);
            }
'@
        Depois  = @'
            // KV Stage: sem aviso preso (build/Corrigir-HISE.ps1). A janela de aviso parava a abertura
            // do programa ate o OK. O script do KV Stage avisa na tela e troca de driver sozinho.
            if (rebuildDevices)
                soundCardSelector->clear(dontSendNotification);
'@
    },
    @{
        Nome    = 'tela do tamanho da janela'
        Arquivo = 'hise410/hi_frontend/frontend/FrontEndProcessor.h'
        Marca   = 'KV Stage: tela do tamanho da janela'
        Antes   = @'
			if(editor != nullptr)
				editor->setBounds(0, 0, editor->getWidth(), editor->getHeight());
		}
'@
        Depois  = @'
			if (editor == nullptr)
				return;

			// KV Stage: tela do tamanho da janela (build/Corrigir-HISE.ps1). Quando quem mudou a
			// janela foi o Windows (maximizar, restaurar), o zoom da tela acompanha.
			// O primeiro tamanho e o da abertura, que ja vem do zoom guardado.
			if (!kvAberta)
				kvAberta = true;
			else if (!kvMudando
				&& (std::abs(getWidth() - editor->getWidth()) > 2 || std::abs(getHeight() - editor->getHeight()) > 2))
				kvAjustar();

			editor->setBounds((getWidth() - editor->getWidth()) / 2, (getHeight() - editor->getHeight()) / 2,
				editor->getWidth(), editor->getHeight());
		}

		// maior zoom em que a interface inteira cabe na janela de agora
		void kvAjustar()
		{
			auto* tela = editor->getChildComponent(0);
			auto* ajustes = dynamic_cast<GlobalSettingManager*>(editor->getAudioProcessor());
			auto* ouvinte = dynamic_cast<GlobalSettingManager::ScaleFactorListener*>(editor.get());

			if (tela == nullptr || ajustes == nullptr || ouvinte == nullptr || getWidth() < 200 || getHeight() < 200
				|| tela->getWidth() < 1 || tela->getHeight() < 1)
				return;

			const double zoom = jlimit(0.25, 2.0, jmin(getWidth() / (double)tela->getWidth(), getHeight() / (double)tela->getHeight()));
			const ScopedValueSetter<bool> svs(kvMudando, true);
			ajustes->setGlobalScaleFactor(zoom, dontSendNotification);
			ouvinte->scaleFactorChanged((float)zoom);
		}

		bool kvAberta = false;  // a janela ja abriu com o tamanho dela
		bool kvMudando = false; // a mudanca de tamanho veio do zoom, nao da janela
'@
    },
    @{
        Nome    = 'zoom com a janela maximizada'
        Arquivo = 'hise410/hi_frontend/frontend/FrontendProcessorEditor.cpp'
        Marca   = 'KV Stage: zoom com a janela maximizada'
        Antes   = @'
            tl->setSize((int)((float)originalSizeX * scaleFactor), (int)((float)originalSizeY * scaleFactor));
			setSize((int)((float)originalSizeX * scaleFactor), (int)((float)originalSizeY * scaleFactor));
			resized();
'@
        Depois  = @'
			// KV Stage: zoom com a janela maximizada (build/Corrigir-HISE.ps1). Maximizada, a janela
			// fica como esta e a tela se ajusta a ela. Fora disso a janela acompanha o zoom.
			setSize((int)((float)originalSizeX * scaleFactor), (int)((float)originalSizeY * scaleFactor));
			resized();

			if (!tl->kvMudando)
			{
				auto* janela = tl->findParentComponentOfClass<ResizableWindow>();

				if (janela != nullptr && janela->isFullScreen())
					tl->kvAjustar();
				else
				{
					const ScopedValueSetter<bool> svs(tl->kvMudando, true);
					tl->setSize(getWidth(), getHeight());
				}

				tl->resized();
			}
'@
    },
    @{
        Nome    = 'janela na frente: ordem guardada'
        Arquivo = 'hise410/hi_scripting/scripting/api/ScriptingApiContent.h'
        Marca   = 'KV Stage: ordem das janelas'
        Antes   = @'
		void removeZLevelListener(ZLevelListener* l)
'@
        Depois  = @'
		// KV Stage: ordem das janelas (build/Corrigir-HISE.ps1). O setZLevel do onInit vem antes de a
		// tela existir e se perdia: quem monta a tela pede a ordem guardada com esta funcao.
		void mandaZLevel()
		{
			if (currentZLevel == ZLevelListener::ZLevel::Default)
				return;

			for (auto l : zLevelListeners)
			{
				if (l != nullptr)
					l->zLevelChanged(currentZLevel);
			}
		}

		void removeZLevelListener(ZLevelListener* l)
'@
    },
    @{
        Nome    = 'janela na frente: ao montar a tela'
        Arquivo = 'hise410/hi_scripting/scripting/components/ScriptingContentComponent.cpp'
        Marca   = 'KV Stage: ordem das janelas'
        Antes   = @'
			addChildComponent(newComponent);
			newComponent->setVisible(sc->isShowing(false));
		}
	}
'@
        Depois  = @'
			addChildComponent(newComponent);
			newComponent->setVisible(sc->isShowing(false));
		}
	}

	// KV Stage: ordem das janelas (build/Corrigir-HISE.ps1). Sem isto o EDITAR, o SETTINGS e a BOUTIQUE
	// ficavam atras de toda peca nova do painel, que o HISE poe no fim da lista.
	for (int i = 0; i < contentData->components.size(); i++)
		contentData->components[i]->mandaZLevel();
'@
    },
    @{
        Nome    = 'troca de tela: espera'
        Arquivo = 'hise410/hi_core/hi_core/UtilityClasses.cpp'
        Marca   = 'KV Stage: troca de tela inteira'
        Antes   = @'
UpdateDispatcher::UpdateDispatcher(MainController* mc_) :
	mc(mc_),
	pendingListeners(8192)
{
	startTimer(30);
}

UpdateDispatcher::~UpdateDispatcher()
{
	pendingListeners.clear();

	stopTimer();
}

void UpdateDispatcher::suspendUpdates(bool shouldSuspendUpdates)
{
	if (shouldSuspendUpdates)
		stopTimer();
	else
		startTimer(30);
}

UpdateDispatcher::Listener::~Listener()
{
	masterReference.clear();
}

void UpdateDispatcher::Listener::cancelPendingUpdate()
{
	if (!pending)
		return;

	cancelled.store(true);
}

void UpdateDispatcher::triggerAsyncUpdateForListener(Listener* l)
{
	pendingListeners.push(WeakReference<Listener>(l));
}

void UpdateDispatcher::timerCallback()
{
	auto& tmp_mc = mc;

	auto f = [tmp_mc](WeakReference<Listener>& l)
	{
		if (l != nullptr)
		{
			l->pending = false;

			if (l->cancelled)
				return MultithreadedQueueHelpers::OK;

			l->handleAsyncUpdate();
		}

		if (tmp_mc->shouldAbortMessageThreadOperation())
			return MultithreadedQueueHelpers::AbortClearing;

		return MultithreadedQueueHelpers::OK;
	};

	pendingListeners.clear(f);
}

AsyncValueTreePropertyListener::AsyncValueTreePropertyListener(ValueTree state_, UpdateDispatcher* dispatcher_):
	state(state_),
	dispatcher(dispatcher_),
	asyncHandler(*this)
{
	pendingPropertyChanges.ensureStorageAllocated(1024);
	state.addListener(this);
}

void AsyncValueTreePropertyListener::valueTreePropertyChanged(ValueTree& v, const Identifier& id)
{
	pendingPropertyChanges.addIfNotAlreadyThere(PropertyChange(v, id));
'@
        Depois  = @'
// KV Stage: troca de tela inteira (build/Corrigir-HISE.ps1). Quem troca de tela muda muitas pecas, e o desenho de
// cada painel vem depois, da linha dos scripts. Quando ela termina (kvTelaPronta), tudo aparece junto.
static CriticalSection kvTrava;
static Array<UpdateDispatcher*> kvTelas;

void kvTelaPronta()
{
	const ScopedLock sl(kvTrava);

	for (auto* tela : kvTelas)
		tela->kvAvisar();
}

UpdateDispatcher::UpdateDispatcher(MainController* mc_) :
	mc(mc_),
	pendingListeners(8192)
{
	startTimer(30);

	const ScopedLock sl(kvTrava);
	kvTelas.add(this);
}

UpdateDispatcher::~UpdateDispatcher()
{
	{
		const ScopedLock sl(kvTrava);
		kvTelas.removeAllInstancesOf(this);
	}

	cancelPendingUpdate();

	pendingListeners.clear();

	stopTimer();
}

void UpdateDispatcher::suspendUpdates(bool shouldSuspendUpdates)
{
	if (shouldSuspendUpdates)
		stopTimer();
	else
		startTimer(30);
}

UpdateDispatcher::Listener::~Listener()
{
	masterReference.clear();
}

void UpdateDispatcher::Listener::cancelPendingUpdate()
{
	if (!pending)
		return;

	cancelled.store(true);
}

void UpdateDispatcher::triggerAsyncUpdateForListener(Listener* l)
{
	pendingListeners.push(WeakReference<Listener>(l));
}

void UpdateDispatcher::timerCallback()
{
	// Enquanto os scripts trabalham, segura a troca (no maximo 5 batidas, 0,15 s) e mostra de uma vez so.
	if (kvTroca && ++kvEspera <= 5)
		return;

	kvTroca = false;
	kvEspera = 0;

	auto& tmp_mc = mc;

	auto f = [tmp_mc](WeakReference<Listener>& l)
	{
		if (l != nullptr)
		{
			l->pending = false;

			if (l->cancelled)
				return MultithreadedQueueHelpers::OK;

			l->handleAsyncUpdate();
		}

		if (tmp_mc->shouldAbortMessageThreadOperation())
			return MultithreadedQueueHelpers::AbortClearing;

		return MultithreadedQueueHelpers::OK;
	};

	pendingListeners.clear(f);
}

AsyncValueTreePropertyListener::AsyncValueTreePropertyListener(ValueTree state_, UpdateDispatcher* dispatcher_):
	state(state_),
	dispatcher(dispatcher_),
	asyncHandler(*this)
{
	pendingPropertyChanges.ensureStorageAllocated(1024);
	state.addListener(this);
}

void AsyncValueTreePropertyListener::valueTreePropertyChanged(ValueTree& v, const Identifier& id)
{
	pendingPropertyChanges.addIfNotAlreadyThere(PropertyChange(v, id));

	static const Identifier kvPecas[] = { "visible", "x", "y", "width", "height" };

	for (const auto& peca : kvPecas)
		if (id == peca && dispatcher != nullptr)
			dispatcher->kvTroca = true;
'@
    },
    @{
        Nome    = 'troca de tela: relogio'
        Arquivo = 'hise410/hi_core/hi_core/UtilityClasses.h'
        Marca   = 'KV Stage: troca de tela inteira'
        Antes   = @'
class UpdateDispatcher : private Timer
{
public:

	UpdateDispatcher(MainController* mc_);;

	~UpdateDispatcher();
'@
        Depois  = @'
class UpdateDispatcher : private Timer,
						 private AsyncUpdater
{
public:

	// KV Stage: troca de tela inteira (build/Corrigir-HISE.ps1)
	std::atomic<bool> kvTroca { false }; // alguma peca apareceu, sumiu ou mudou de lugar
	int kvEspera = 0;                    // batidas do relogio que ja esperou

	// os scripts terminaram a troca, com o desenho dos paineis: ja pode aparecer
	void kvAvisar()
	{
		kvTroca = false;

		if (!pendingListeners.isEmpty())
			AsyncUpdater::triggerAsyncUpdate();
	}

	void handleAsyncUpdate() override
	{
		if (isTimerRunning())
			timerCallback();
	}

	UpdateDispatcher(MainController* mc_);;

	~UpdateDispatcher();
'@
    },
    @{
        Nome    = 'troca de tela: desenho guardado'
        Arquivo = 'hise410/hi_core/hi_core/MiscComponents.h'
        Marca   = 'KV Stage: troca de tela inteira'
        Antes   = @'
		void flush(uint64_t perfettoTrackId);
'@
        Depois  = @'
		void flush(uint64_t perfettoTrackId);

		// KV Stage: troca de tela inteira (build/Corrigir-HISE.ps1). O desenho novo de um painel fica
		// guardado e so aparece junto com as pecas dele.
		void kvGuardar()
		{
			SpinLock::ScopedLockType sl(lock);
			kvProntas.swapWith(currentActions);
			currentActions.clear();
			layerStack.clear();
			kvTem = true;
		}

		void kvMostrar()
		{
			{
				SpinLock::ScopedLockType sl(lock);

				if (!kvTem)
					return;

				nextActions.swapWith(kvProntas);
				kvProntas.clear();
				kvTem = false;
			}

			handleAsyncUpdate();
		}

		ReferenceCountedArray<ActionBase> kvProntas;
		bool kvTem = false;
'@
    },
    @{
        Nome    = 'troca de tela: painel'
        Arquivo = 'hise410/hi_scripting/scripting/api/ScriptingApiContent.h'
        Marca   = 'KV Stage: troca de tela inteira'
        Antes   = @'
		ReferenceCountedObjectPtr<ScriptingObjects::GraphicsObject> graphics;

		var paintRoutine;
'@
        Depois  = @'
		ReferenceCountedObjectPtr<ScriptingObjects::GraphicsObject> graphics;

		// KV Stage: troca de tela inteira (build/Corrigir-HISE.ps1)
		struct KvPintura : public UpdateDispatcher::Listener
		{
			KvPintura(ScriptPanel& p);
			void handleAsyncUpdate() override;
			ScriptPanel& painel;
		};

		KvPintura kvPintura { *this };

		var paintRoutine;
'@
    },
    @{
        Nome    = 'troca de tela: pintura'
        Arquivo = 'hise410/hi_scripting/scripting/api/ScriptingApiContent.cpp'
        Marca   = 'KV Stage: troca de tela inteira'
        Antes   = @'
	graphics->getDrawHandler().flush(lastId);

	return true;
}
'@
        Depois  = @'
	// KV Stage: troca de tela inteira (build/Corrigir-HISE.ps1): o desenho aparece no mesmo
	// momento em que as pecas da tela mudam.
	graphics->getDrawHandler().kvGuardar();
	kvPintura.triggerAsyncUpdate();

	return true;
}

ScriptingApi::Content::ScriptPanel::KvPintura::KvPintura(ScriptPanel& p) :
	Listener(p.getScriptProcessor()->getScriptingContent()->getUpdateDispatcher()),
	painel(p)
{}

void ScriptingApi::Content::ScriptPanel::KvPintura::handleAsyncUpdate()
{
	painel.graphics->getDrawHandler().kvMostrar();
}
'@
    },
    @{
        Nome    = 'troca de tela: fim da linha dos scripts'
        Arquivo = 'hise410/hi_scripting/scripting/ScriptProcessor.cpp'
        Marca   = 'KV Stage: troca de tela inteira'
        Antes   = @'
void JavascriptThreadPool::run()
{
	while (!threadShouldExit())
	{
		{
			PerfettoHelpers::setCurrentThreadName("Scripting Thread");
			
			TRACE_SCRIPTING("script thread execution");

			Array<WeakReference<JavascriptProcessor>> compiledProcessors;
			compiledProcessors.ensureStorageAllocated(16);

			auto r = executeQueue(Task::LowPriorityCallbackExecution, compiledProcessors);
			
			if (!r.wasOk() && r.getErrorMessage() != "Engine is dangling")
			{
				debugError(getMainController()->getMainSynthChain(), r.getErrorMessage());
			}
		}
'@
        Depois  = @'
void kvTelaPronta(); // fica em UtilityClasses.cpp

void JavascriptThreadPool::run()
{
	while (!threadShouldExit())
	{
		{
			PerfettoHelpers::setCurrentThreadName("Scripting Thread");
			
			TRACE_SCRIPTING("script thread execution");

			Array<WeakReference<JavascriptProcessor>> compiledProcessors;
			compiledProcessors.ensureStorageAllocated(16);

			auto r = executeQueue(Task::LowPriorityCallbackExecution, compiledProcessors);
			
			if (!r.wasOk() && r.getErrorMessage() != "Engine is dangling")
			{
				debugError(getMainController()->getMainSynthChain(), r.getErrorMessage());
			}
		}

		kvTelaPronta(); // KV Stage: troca de tela inteira (build/Corrigir-HISE.ps1)
'@
    }
)

$falhou = $false
foreach ($c in $correcoes) {
    $arquivo = Join-Path $Raiz $c.Arquivo
    $original = "$arquivo.original"

    if ($Desfazer) {
        if (-not (Test-Path $original)) { Write-Host "   OK: $($c.Nome): nada para desfazer"; continue }
        Copy-Item -Force $original $arquivo
        # data nova, para o Visual Studio compilar o arquivo de novo no proximo export
        (Get-Item $arquivo).LastWriteTime = Get-Date
        Remove-Item $original
        Write-Host "   OK: $($c.Nome): o arquivo do HISE voltou como era; exporte o KVStage.exe de novo"
        continue
    }

    if (-not (Test-Path $arquivo)) {
        Write-Host "   ATENCAO: nao achei $arquivo" -ForegroundColor Yellow
        $falhou = $true
        continue
    }
    $texto = $latin1.GetString([IO.File]::ReadAllBytes($arquivo))
    if ($texto.Contains($c.Marca)) { Write-Host "   OK: $($c.Nome): ja esta corrigido no codigo do HISE" -ForegroundColor Green; continue }

    $jaTinha = $texto.Contains('KV Stage: ')
    $crlf = $texto.Contains("`r`n")
    if ($crlf) { $texto = $texto.Replace("`r`n", "`n") }
    $antes = $c.Antes.Replace("`r`n", "`n")
    $depois = $c.Depois.Replace("`r`n", "`n")
    $pos = $texto.IndexOf($antes, [StringComparison]::Ordinal)
    if ($pos -lt 0 -or $texto.IndexOf($antes, $pos + 1, [StringComparison]::Ordinal) -ge 0) {
        Write-Host "   ATENCAO: $($c.Nome): o codigo do HISE e diferente do 4.1.0 esperado; nao mudei este arquivo" -ForegroundColor Yellow
        $falhou = $true
        continue
    }
    $texto = $texto.Substring(0, $pos) + $depois + $texto.Substring($pos + $antes.Length)
    if ($crlf) { $texto = $texto.Replace("`n", "`r`n") }
    # dois itens podem mudar o mesmo arquivo: o .original e sempre o do HISE, sem correcao nenhuma
    if (-not ((Test-Path $original) -and $jaTinha)) { Copy-Item -Force $arquivo $original }
    [IO.File]::WriteAllBytes($arquivo, $latin1.GetBytes($texto))
    Write-Host "   OK: $($c.Nome): corrigido no codigo do HISE. Vale depois de exportar o KVStage.exe" -ForegroundColor Green
}
if ($falhou) { exit 1 }
exit 0
