import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { HexInput } from '../HexInput';

describe('HexInput', () => {
  const defaultProps = {
    onLoad: vi.fn(),
  };

  it('should render textarea and button', () => {
    render(<HexInput {...defaultProps} />);
    
    expect(screen.getByPlaceholderText(/enter hex opcodes/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /load instructions/i })).toBeInTheDocument();
  });

  it('should update textarea value when typing', async () => {
    const user = userEvent.setup();
    
    render(<HexInput {...defaultProps} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i) as HTMLTextAreaElement;
    
    await user.type(textarea, '3E 42 00');
    
    expect(textarea.value).toBe('3E 42 00');
  });

  it('should load hex string when clicking button', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.type(textarea, '3E 42 00 76');
    await user.click(button);
    
    expect(onLoad).toHaveBeenCalledWith('3E 42 00 76', 0x0100);
  });

  it('should load at address 0x0100 by default', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.type(textarea, '00');
    await user.click(button);
    
    expect(onLoad).toHaveBeenCalledWith('00', 0x0100);
  });

  it('should load hex string with Ctrl+Enter', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    
    await user.type(textarea, 'C3 50 01');
    await user.keyboard('{Control>}{Enter}{/Control}');
    
    expect(onLoad).toHaveBeenCalledWith('C3 50 01', 0x0100);
  });

  it('should not load with Enter key alone', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    
    await user.type(textarea, '00{Enter}');
    
    expect(onLoad).not.toHaveBeenCalled();
  });

  it('should clear input after loading', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i) as HTMLTextAreaElement;
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.type(textarea, '00 C3 50 01');
    await user.click(button);
    
    expect(textarea.value).toBe('');
  });

  it('should not load empty input', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.click(button);
    
    expect(onLoad).not.toHaveBeenCalled();
  });

  it('should not load whitespace-only input', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.type(textarea, '   ');
    await user.click(button);
    
    expect(onLoad).not.toHaveBeenCalled();
  });

  it('should handle various hex formats', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    // Test with different spacing
    await user.type(textarea, '3E42  00   76');
    await user.click(button);
    
    expect(onLoad).toHaveBeenCalledWith('3E42  00   76', 0x0100);
  });

  it('should handle lowercase hex input', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.type(textarea, 'af 3e c3');
    await user.click(button);
    
    expect(onLoad).toHaveBeenCalledWith('af 3e c3', 0x0100);
  });

  it('should handle multiline hex input', async () => {
    const user = userEvent.setup();
    const onLoad = vi.fn();
    
    render(<HexInput {...defaultProps} onLoad={onLoad} />);
    
    const textarea = screen.getByPlaceholderText(/enter hex opcodes/i);
    const button = screen.getByRole('button', { name: /load instructions/i });
    
    await user.type(textarea, '3E 42{Enter}06 10{Enter}00 76');
    await user.click(button);
    
    expect(onLoad).toHaveBeenCalledWith('3E 42\n06 10\n00 76', 0x0100);
  });

  it('should allow resizing textarea', () => {
    const { container } = render(<HexInput {...defaultProps} />);
    
    const textarea = container.querySelector('textarea');
    const styles = window.getComputedStyle(textarea!);
    
    // Check that resize is set to vertical
    expect(styles.resize).toBe('vertical');
  });
});
