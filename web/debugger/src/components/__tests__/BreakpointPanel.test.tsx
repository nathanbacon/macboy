import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { BreakpointPanel } from '../BreakpointPanel';

describe('BreakpointPanel', () => {
  const defaultProps = {
    breakpoints: [] as number[],
    onAdd: vi.fn(),
    onRemove: vi.fn(),
    onClear: vi.fn(),
  };

  it('should render with empty breakpoints', () => {
    render(<BreakpointPanel {...defaultProps} />);
    
    expect(screen.getByText('Breakpoints')).toBeInTheDocument();
    expect(screen.getByPlaceholderText(/address/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /add/i })).toBeInTheDocument();
  });

  it('should display list of breakpoints', () => {
    const props = {
      ...defaultProps,
      breakpoints: [0x0100, 0x0150, 0x0200],
    };
    
    render(<BreakpointPanel {...props} />);
    
    expect(screen.getByText('0100')).toBeInTheDocument();
    expect(screen.getByText('0150')).toBeInTheDocument();
    expect(screen.getByText('0200')).toBeInTheDocument();
  });

  it('should add breakpoint with valid hex address', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i);
    const addButton = screen.getByRole('button', { name: /add/i });
    
    await user.type(input, '0150');
    await user.click(addButton);
    
    expect(onAdd).toHaveBeenCalledWith(0x0150);
  });

  it('should handle hex address without 0x prefix', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i);
    const addButton = screen.getByRole('button', { name: /add/i });
    
    await user.type(input, 'C350');
    await user.click(addButton);
    
    expect(onAdd).toHaveBeenCalledWith(0xC350);
  });

  it('should handle hex address with 0x prefix', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i);
    const addButton = screen.getByRole('button', { name: /add/i });
    
    await user.type(input, '0x0100');
    await user.click(addButton);
    
    expect(onAdd).toHaveBeenCalledWith(0x0100);
  });

  it('should not add breakpoint with invalid address', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i);
    const addButton = screen.getByRole('button', { name: /add/i });
    
    await user.type(input, 'GGGG');
    await user.click(addButton);
    
    expect(onAdd).not.toHaveBeenCalled();
  });

  it('should not add breakpoint with empty input', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const addButton = screen.getByRole('button', { name: /add/i });
    
    await user.click(addButton);
    
    expect(onAdd).not.toHaveBeenCalled();
  });

  it('should clear input after adding breakpoint', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i) as HTMLInputElement;
    const addButton = screen.getByRole('button', { name: /add/i });
    
    await user.type(input, '0100');
    await user.click(addButton);
    
    expect(input.value).toBe('');
  });

  it('should remove breakpoint when clicking remove button', async () => {
    const user = userEvent.setup();
    const onRemove = vi.fn();
    const props = {
      ...defaultProps,
      breakpoints: [0x0100, 0x0150],
      onRemove,
    };
    
    render(<BreakpointPanel {...props} />);
    
    const removeButtons = screen.getAllByRole('button', { name: /remove/i });
    await user.click(removeButtons[0]);
    
    expect(onRemove).toHaveBeenCalledWith(0x0100);
  });

  it('should clear all breakpoints', async () => {
    const user = userEvent.setup();
    const onClear = vi.fn();
    const props = {
      ...defaultProps,
      breakpoints: [0x0100, 0x0150, 0x0200],
      onClear,
    };
    
    render(<BreakpointPanel {...props} />);
    
    const clearButton = screen.getByRole('button', { name: /clear all/i });
    await user.click(clearButton);
    
    expect(onClear).toHaveBeenCalled();
  });

  it('should not show clear button when no breakpoints', () => {
    render(<BreakpointPanel {...defaultProps} />);
    
    expect(screen.queryByRole('button', { name: /clear all/i })).not.toBeInTheDocument();
  });

  it('should show empty state message when no breakpoints', () => {
    render(<BreakpointPanel {...defaultProps} />);
    
    expect(screen.getByText(/no breakpoints/i)).toBeInTheDocument();
  });

  it('should handle Enter key to add breakpoint', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i);
    
    await user.type(input, '0200{Enter}');
    
    expect(onAdd).toHaveBeenCalledWith(0x0200);
  });

  it('should validate address is within 16-bit range', async () => {
    const user = userEvent.setup();
    const onAdd = vi.fn();
    
    render(<BreakpointPanel {...defaultProps} onAdd={onAdd} />);
    
    const input = screen.getByPlaceholderText(/address/i);
    const addButton = screen.getByRole('button', { name: /add/i });
    
    // Try adding address > 0xFFFF
    await user.type(input, '10000');
    await user.click(addButton);
    
    expect(onAdd).not.toHaveBeenCalled();
  });
});
