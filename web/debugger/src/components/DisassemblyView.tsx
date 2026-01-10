import { useState, useEffect } from 'react';
import styled from 'styled-components';
import type { DisassembledInstruction } from '../types/emulator';

const Container = styled.div`
  height: 100%;
  overflow-y: auto;
  padding: 12px;
`;

const InstructionRow = styled.div<{ $isCurrent: boolean; $hasBreakpoint: boolean }>`
  display: grid;
  grid-template-columns: 20px 60px 80px 1fr;
  gap: 12px;
  font-family: 'JetBrains Mono', 'Courier New', monospace;
  font-size: 13px;
  padding: 4px 8px;
  border-radius: 2px;
  cursor: pointer;
  
  background: ${p => p.$isCurrent ? 'var(--highlight)' : 'transparent'};
  
  &:hover {
    background: ${p => p.$isCurrent ? 'var(--highlight)' : 'var(--bg-tertiary)'};
  }
  
  .breakpoint {
    color: ${p => p.$hasBreakpoint ? 'var(--error)' : 'transparent'};
    font-weight: bold;
    user-select: none;
  }
  
  .address {
    color: var(--text-secondary);
  }
  
  .bytes {
    color: var(--text-secondary);
    font-size: 11px;
  }
  
  .instruction {
    color: var(--text-primary);
    
    .mnemonic {
      color: var(--accent-primary);
      font-weight: 600;
    }
    
    .operands {
      color: var(--text-primary);
    }
  }
`;

interface Props {
  getDisassembly: (address: number, count: number) => DisassembledInstruction[];
  currentPC: number;
  breakpoints: number[];
  onToggleBreakpoint: (address: number) => void;
}

export function DisassemblyView({ getDisassembly, currentPC, breakpoints, onToggleBreakpoint }: Props) {
  const [instructions, setInstructions] = useState<DisassembledInstruction[]>([]);
  
  useEffect(() => {
    // Center disassembly around PC, defaulting to 0x0100 if PC is 0
    const pc = currentPC || 0x0100;
    const startAddr = Math.max(0, pc - 64);
    const disasm = getDisassembly(startAddr, 40);
    setInstructions(disasm);
  }, [currentPC, getDisassembly]);
  
  return (
    <Container>
      <h3 style={{ marginBottom: 12 }}>Disassembly</h3>
      {instructions.map(instr => (
        <InstructionRow
          key={instr.address}
          $isCurrent={instr.address === currentPC}
          $hasBreakpoint={breakpoints.includes(instr.address)}
          onClick={() => onToggleBreakpoint(instr.address)}
        >
          <span className="breakpoint">●</span>
          <span className="address">{instr.address.toString(16).toUpperCase().padStart(4, '0')}</span>
          <span className="bytes">
            {instr.bytes.map(b => b.toString(16).toUpperCase().padStart(2, '0')).join(' ')}
          </span>
          <span className="instruction">
            <span className="mnemonic">{instr.mnemonic}</span>
            {instr.operands && <span className="operands"> {instr.operands}</span>}
          </span>
        </InstructionRow>
      ))}
    </Container>
  );
}
