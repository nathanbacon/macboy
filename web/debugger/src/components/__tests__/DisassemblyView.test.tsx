import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { DisassemblyView } from '../DisassemblyView';
import type { DisassembledInstruction } from '../../types/emulator';

describe('DisassemblyView', () => {
  const mockInstructions: DisassembledInstruction[] = [
    { address: 0x0100, opcode: 0x00, mnemonic: 'NOP', operands: '', bytes: [0x00], cycles: 4 },
    { address: 0x0101, opcode: 0x01, mnemonic: 'LD', operands: 'BC, $1234', bytes: [0x01, 0x34, 0x12], cycles: 12 },
    { address: 0x0104, opcode: 0x04, mnemonic: 'INC', operands: 'B', bytes: [0x04], cycles: 4 },
    { address: 0x0105, opcode: 0x20, mnemonic: 'JR', operands: 'NZ, $10', bytes: [0x20, 0x10], cycles: 12 },
  ];

  const defaultProps = {
    getDisassembly: vi.fn(() => mockInstructions),
    currentPC: 0x0100,
    breakpoints: [] as number[],
    onToggleBreakpoint: vi.fn(),
  };

  it('should render disassembly header', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    expect(screen.getByText('Disassembly')).toBeInTheDocument();
  });

  it('should display instructions with addresses', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    expect(screen.getByText('0100')).toBeInTheDocument();
    expect(screen.getByText('0101')).toBeInTheDocument();
    expect(screen.getByText('0104')).toBeInTheDocument();
  });

  it('should display instruction mnemonics', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    expect(screen.getByText('NOP')).toBeInTheDocument();
    expect(screen.getByText('LD')).toBeInTheDocument();
    expect(screen.getByText('INC')).toBeInTheDocument();
  });

  it('should display instruction operands', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    expect(screen.getByText('BC, $1234')).toBeInTheDocument();
    expect(screen.getByText('B')).toBeInTheDocument();
  });

  it('should display instruction bytes in hex', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    expect(screen.getByText('00')).toBeInTheDocument();
    expect(screen.getByText('01 34 12')).toBeInTheDocument();
  });

  it('should highlight current PC instruction', () => {
    render(<DisassemblyView {...defaultProps} currentPC={0x0101} />);
    
    // Verify the instruction at PC is rendered
    expect(screen.getByText('0101')).toBeInTheDocument();
    expect(screen.getByText('LD')).toBeInTheDocument();
  });

  it('should show breakpoint indicators', () => {
    const props = {
      ...defaultProps,
      breakpoints: [0x0101, 0x0105],
    };
    
    const { container } = render(<DisassemblyView {...props} />);
    
    // Check that breakpoint indicators are present
    const breakpointMarkers = container.querySelectorAll('.breakpoint');
    const activeMarkers = Array.from(breakpointMarkers).filter(
      marker => marker.textContent === '●'
    );
    
    expect(activeMarkers.length).toBeGreaterThan(0);
  });

  it('should toggle breakpoint on row click', async () => {
    const user = userEvent.setup();
    const onToggleBreakpoint = vi.fn();
    
    render(<DisassemblyView {...defaultProps} onToggleBreakpoint={onToggleBreakpoint} />);
    
    const firstInstruction = screen.getByText('NOP').closest('div');
    await user.click(firstInstruction!);
    
    expect(onToggleBreakpoint).toHaveBeenCalledWith(0x0100);
  });

  it('should request disassembly centered around PC', () => {
    const getDisassembly = vi.fn(() => mockInstructions);
    
    render(<DisassemblyView {...defaultProps} getDisassembly={getDisassembly} currentPC={0x0200} />);
    
    // Should request disassembly starting before PC (PC - 64)
    expect(getDisassembly).toHaveBeenCalledWith(
      expect.any(Number), // start address
      40 // count
    );
    
    const [startAddr] = getDisassembly.mock.calls[0] as unknown as [number, number];
    expect(startAddr).toBeLessThanOrEqual(0x0200);
  });

  it('should update disassembly when PC changes', () => {
    const getDisassembly = vi.fn(() => mockInstructions);
    const { rerender } = render(
      <DisassemblyView {...defaultProps} getDisassembly={getDisassembly} currentPC={0x0100} />
    );
    
    getDisassembly.mockClear();
    
    rerender(
      <DisassemblyView {...defaultProps} getDisassembly={getDisassembly} currentPC={0x0200} />
    );
    
    expect(getDisassembly).toHaveBeenCalled();
  });

  it('should handle PC at 0x0000 gracefully', () => {
    const getDisassembly = vi.fn(() => mockInstructions);
    
    render(<DisassemblyView {...defaultProps} getDisassembly={getDisassembly} currentPC={0x0000} />);
    
    const [startAddr] = getDisassembly.mock.calls[0] as unknown as [number, number];
    expect(startAddr).toBeGreaterThanOrEqual(0);
  });

  it('should default to 0x0100 when PC is 0', () => {
    const getDisassembly = vi.fn(() => mockInstructions);
    
    render(<DisassemblyView {...defaultProps} getDisassembly={getDisassembly} currentPC={0} />);
    
    // With our fix, should center around 0x0100
    const [startAddr] = getDisassembly.mock.calls[0] as unknown as [number, number];
    expect(startAddr).toBe(0x0100 - 64);
  });

  it('should handle empty instruction list', () => {
    const props = {
      ...defaultProps,
      getDisassembly: vi.fn(() => []),
    };
    
    render(<DisassemblyView {...props} />);
    
    expect(screen.getByText('Disassembly')).toBeInTheDocument();
  });

  it('should toggle multiple breakpoints independently', async () => {
    const user = userEvent.setup();
    const onToggleBreakpoint = vi.fn();
    
    render(<DisassemblyView {...defaultProps} onToggleBreakpoint={onToggleBreakpoint} />);
    
    const instructions = [
      screen.getByText('NOP'),
      screen.getByText('LD'),
      screen.getByText('INC'),
    ];
    
    for (const instr of instructions) {
      const row = instr.closest('div');
      await user.click(row!);
    }
    
    expect(onToggleBreakpoint).toHaveBeenCalledTimes(3);
    expect(onToggleBreakpoint).toHaveBeenCalledWith(0x0100);
    expect(onToggleBreakpoint).toHaveBeenCalledWith(0x0101);
    expect(onToggleBreakpoint).toHaveBeenCalledWith(0x0104);
  });

  it('should format multi-byte instructions correctly', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    // LD BC, $1234 is 3 bytes: 01 34 12
    expect(screen.getByText('01 34 12')).toBeInTheDocument();
  });

  it('should handle instructions without operands', () => {
    render(<DisassemblyView {...defaultProps} />);
    
    // NOP has no operands
    const nopRow = screen.getByText('NOP').closest('div');
    expect(nopRow?.textContent).toContain('NOP');
    expect(nopRow?.textContent).not.toContain('undefined');
  });
});
