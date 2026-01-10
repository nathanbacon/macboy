import styled from 'styled-components';
import type { RegisterState } from '../types/emulator';

const Panel = styled.section`
  background: var(--bg-secondary);
  border-radius: 4px;
  padding: 12px;
`;

const RegisterGrid = styled.div`
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 4px;
  margin-bottom: 8px;
`;

const RegisterRow = styled.div`
  display: flex;
  justify-content: space-between;
  font-family: 'JetBrains Mono', 'Courier New', monospace;
  font-size: 13px;
  
  .label { color: var(--text-secondary); }
  .value { color: var(--accent-primary); font-weight: 600; }
`;

const FlagRow = styled.div`
  display: flex;
  gap: 8px;
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
`;

const Flag = styled.span<{ $active: boolean }>`
  padding: 2px 6px;
  border-radius: 2px;
  font-size: 11px;
  font-weight: 600;
  font-family: monospace;
  background: ${p => p.$active ? 'var(--accent-primary)' : 'var(--bg-tertiary)'};
  color: ${p => p.$active ? 'white' : 'var(--text-secondary)'};
`;

interface Props {
  registers: RegisterState | null;
  onSetRegister: (reg: string, value: number) => void;
}

export function RegisterPanel({ registers }: Props) {
  if (!registers) return null;

  const formatHex = (value: number, digits: number) => 
    value.toString(16).toUpperCase().padStart(digits, '0');

  const getFlagsAsByte = (flags: RegisterState['flags']): number => {
    return (
      (flags.zero ? 0x80 : 0) |
      (flags.negative ? 0x40 : 0) |
      (flags.half_carry ? 0x20 : 0) |
      (flags.carry ? 0x10 : 0)
    );
  };

  const regs8 = [
    ['A', registers.a], ['F', getFlagsAsByte(registers.flags)],
    ['B', registers.b], ['C', registers.c],
    ['D', registers.d], ['E', registers.e],
    ['H', registers.h], ['L', registers.l],
  ] as const;

  const regs16 = [
    ['PC', registers.pc],
    ['SP', registers.sp],
  ] as const;

  return (
    <Panel>
      <h3>Registers</h3>
      <RegisterGrid>
        {regs8.map(([name, value]) => (
          <RegisterRow key={name}>
            <span className="label">{name}</span>
            <span className="value">${formatHex(value, 2)}</span>
          </RegisterRow>
        ))}
      </RegisterGrid>
      
      {regs16.map(([name, value]) => (
        <RegisterRow key={name}>
          <span className="label">{name}</span>
          <span className="value">${formatHex(value, 4)}</span>
        </RegisterRow>
      ))}

      <FlagRow>
        <Flag $active={registers.flags.zero}>Z</Flag>
        <Flag $active={registers.flags.negative}>N</Flag>
        <Flag $active={registers.flags.half_carry}>H</Flag>
        <Flag $active={registers.flags.carry}>C</Flag>
      </FlagRow>
      
      <RegisterRow style={{ marginTop: 8 }}>
        <span className="label">Cycles</span>
        <span className="value">{registers.ticks}</span>
      </RegisterRow>
    </Panel>
  );
}
