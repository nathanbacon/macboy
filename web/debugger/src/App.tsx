import { useEmulator } from './hooks/useEmulator';
import { ControlPanel } from './components/ControlPanel';
import { RegisterPanel } from './components/RegisterPanel';
import { DisassemblyView } from './components/DisassemblyView';
import { MemoryViewer } from './components/MemoryViewer';
import { BreakpointPanel } from './components/BreakpointPanel';
import { RomLoader } from './components/RomLoader';
import { HexInput } from './components/HexInput';
import { CodeSnippets } from './components/CodeSnippets';
import styled from 'styled-components';

const AppContainer = styled.div`
  display: grid;
  grid-template-rows: auto 1fr auto;
  grid-template-columns: 280px 1fr 320px;
  height: 100vh;
  gap: 8px;
  padding: 8px;
  background: var(--bg-primary);
  color: var(--text-primary);
`;

const Header = styled.header`
  grid-column: 1 / -1;
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 8px 16px;
  background: var(--bg-secondary);
  border-radius: 4px;
`;

const Sidebar = styled.aside`
  display: flex;
  flex-direction: column;
  gap: 8px;
  overflow-y: auto;
`;

const MainPane = styled.main`
  background: var(--bg-secondary);
  border-radius: 4px;
  overflow: hidden;
`;

const Footer = styled.footer`
  grid-column: 1 / -1;
`;

const ErrorBanner = styled.div`
  color: var(--error);
  font-weight: 500;
`;

export function App() {
  const emulator = useEmulator();

  const handleRomLoad = async (file: File) => {
    const arrayBuffer = await file.arrayBuffer();
    const uint8Array = new Uint8Array(arrayBuffer);
    emulator.loadRom(uint8Array);
  };

  if (!emulator.isLoaded) {
    return <div>Loading WASM module...</div>;
  }

  return (
    <AppContainer>
      <Header>
        <RomLoader 
          onLoad={handleRomLoad} 
          cartridgeInfo={emulator.cartridgeInfo} 
        />
        {emulator.error && <ErrorBanner>{emulator.error}</ErrorBanner>}
      </Header>

      <Sidebar>
        <ControlPanel
          onStep={emulator.step}
          onRun={emulator.run}
          onPause={emulator.pause}
          onReset={emulator.reset}
          isRunning={emulator.isRunning}
        />
        <RegisterPanel
          registers={emulator.registers}
          onSetRegister={emulator.setRegister}
        />
        <BreakpointPanel
          breakpoints={emulator.breakpoints}
          onAdd={emulator.addBreakpoint}
          onRemove={emulator.removeBreakpoint}
          onClear={emulator.clearBreakpoints}
        />
        <CodeSnippets
          onLoadSnippet={emulator.loadCustomInstructions}
          disabled={!emulator.isLoaded}
        />
      </Sidebar>

      <MainPane>
        <DisassemblyView
          getDisassembly={emulator.getDisassembly}
          currentPC={emulator.registers?.pc ?? 0}
          breakpoints={emulator.breakpoints}
          onToggleBreakpoint={(addr) => 
            emulator.breakpoints.includes(addr) 
              ? emulator.removeBreakpoint(addr) 
              : emulator.addBreakpoint(addr)
          }
        />
      </MainPane>

      <Sidebar>
        <MemoryViewer getMemory={emulator.getMemory} />
      </Sidebar>

      <Footer>
        <HexInput onLoad={emulator.loadHexInstructions} />
      </Footer>
    </AppContainer>
  );
}
