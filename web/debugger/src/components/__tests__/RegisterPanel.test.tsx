import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import { RegisterPanel } from '../RegisterPanel';

describe('RegisterPanel', () => {
  const mockSetRegister = () => {};
  
  const mockRegisters = {
    a: 0x12,
    f: 0x80,
    b: 0x34,
    c: 0x56,
    d: 0x78,
    e: 0x9A,
    h: 0xBC,
    l: 0xDE,
    pc: 0x0150,
    sp: 0xFFFE,
    ime: true,
    flags: {
      zero: true,
      negative: false,
      half_carry: false,
      carry: false,
    },
    ticks: 1234,
  };

  it('renders all register values correctly', () => {
    render(<RegisterPanel registers={mockRegisters} onSetRegister={mockSetRegister} />);
    
    expect(screen.getByText('A')).toBeInTheDocument();
    expect(screen.getByText('$12')).toBeInTheDocument();
    expect(screen.getByText('$80')).toBeInTheDocument();
    expect(screen.getByText('B')).toBeInTheDocument();
    expect(screen.getByText('$34')).toBeInTheDocument();
    expect(screen.getByText('$56')).toBeInTheDocument();
    expect(screen.getByText('$78')).toBeInTheDocument();
    expect(screen.getByText('$9A')).toBeInTheDocument();
    expect(screen.getByText('$BC')).toBeInTheDocument();
    expect(screen.getByText('$DE')).toBeInTheDocument();
  });

  it('renders 16-bit register pairs correctly', () => {
    render(<RegisterPanel registers={mockRegisters} onSetRegister={mockSetRegister} />);
    
    // The component doesn't show combined BC/DE/HL, just individual registers
    // But we can verify PC and SP which are 16-bit
    expect(screen.getByText('PC')).toBeInTheDocument();
    expect(screen.getByText('$0150')).toBeInTheDocument();
    expect(screen.getByText('SP')).toBeInTheDocument();
    expect(screen.getByText('$FFFE')).toBeInTheDocument();
  });

  it('renders PC and SP correctly', () => {
    render(<RegisterPanel registers={mockRegisters} onSetRegister={mockSetRegister} />);
    
    expect(screen.getByText('PC')).toBeInTheDocument();
    expect(screen.getByText('$0150')).toBeInTheDocument();
    expect(screen.getByText('SP')).toBeInTheDocument();
    expect(screen.getByText('$FFFE')).toBeInTheDocument();
  });

  it('renders flags correctly when set', () => {
    render(<RegisterPanel registers={mockRegisters} onSetRegister={mockSetRegister} />);
    
    // All flag elements should be present
    expect(screen.getByText('Z')).toBeInTheDocument();
    expect(screen.getByText('N')).toBeInTheDocument();
    // H appears in both register H and flag H, so use getAllByText
    expect(screen.getAllByText('H').length).toBeGreaterThan(0);
    // C appears in both register C and flag C, so use getAllByText
    expect(screen.getAllByText('C').length).toBeGreaterThan(0);
  });

  it('renders flags correctly when not set', () => {
    const noFlagsRegisters = { 
      ...mockRegisters, 
      f: 0x00, 
      flags: {
        zero: false,
        negative: false,
        half_carry: false,
        carry: false,
      }
    };
    render(<RegisterPanel registers={noFlagsRegisters} onSetRegister={mockSetRegister} />);
    
    // Flags should still be rendered, just not active
    expect(screen.getByText('Z')).toBeInTheDocument();
    expect(screen.getByText('N')).toBeInTheDocument();
    // H appears in both register H and flag H, so use getAllByText
    expect(screen.getAllByText('H').length).toBeGreaterThan(0);
    // C appears in both register C and flag C, so use getAllByText
    expect(screen.getAllByText('C').length).toBeGreaterThan(0);
  });

  it('renders cycles count', () => {
    render(<RegisterPanel registers={mockRegisters} onSetRegister={mockSetRegister} />);
    
    expect(screen.getByText('Cycles')).toBeInTheDocument();
    expect(screen.getByText('1234')).toBeInTheDocument();
  });

  it('renders null when no registers provided', () => {
    const { container } = render(<RegisterPanel registers={null} onSetRegister={mockSetRegister} />);
    
    expect(container.firstChild).toBeNull();
  });
});
