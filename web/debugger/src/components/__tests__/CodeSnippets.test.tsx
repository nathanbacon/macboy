import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { CodeSnippets } from '../CodeSnippets';

describe('CodeSnippets', () => {
  it('renders all code snippets', () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} />);
    
    expect(screen.getByText('Code Snippets')).toBeInTheDocument();
    expect(screen.getByText('Add Two Numbers')).toBeInTheDocument();
    expect(screen.getByText('Simple Loop (5 iterations)')).toBeInTheDocument();
    expect(screen.getByText('Copy Byte to Memory')).toBeInTheDocument();
    expect(screen.getByText('Increment Register Loop')).toBeInTheDocument();
    expect(screen.getByText('16-bit Math')).toBeInTheDocument();
    expect(screen.getByText('Conditional Branch')).toBeInTheDocument();
    expect(screen.getByText('Stack Operations')).toBeInTheDocument();
    expect(screen.getByText('Bit Manipulation')).toBeInTheDocument();
  });

  it('loads a snippet with default address', () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} />);
    
    const loadButtons = screen.getAllByText('Load');
    fireEvent.click(loadButtons[0]); // Click first snippet's load button
    
    expect(mockOnLoad).toHaveBeenCalledTimes(1);
    const [bytes, address] = mockOnLoad.mock.calls[0] as [Uint8Array, number];
    
    // First snippet is "Add Two Numbers" with bytes [0x3E, 0x05, 0x06, 0x03, 0x80]
    expect(Array.from(bytes)).toEqual([0x3E, 0x05, 0x06, 0x03, 0x80]);
    expect(address).toBe(0x0100);
  });

  it('loads a snippet with custom address', () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} />);
    
    const addressInputs = screen.getAllByPlaceholderText(/100/i);
    const firstInput = addressInputs[0];
    
    // Change address to 0x0200
    fireEvent.change(firstInput, { target: { value: '0200' } });
    
    const loadButtons = screen.getAllByText('Load');
    fireEvent.click(loadButtons[0]);
    
    expect(mockOnLoad).toHaveBeenCalledTimes(1);
    const [, address] = mockOnLoad.mock.calls[0] as [Uint8Array, number];
    expect(address).toBe(0x0200);
  });

  it('shows error for invalid address', async () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} />);
    
    const addressInputs = screen.getAllByPlaceholderText(/100/i);
    const firstInput = addressInputs[0];
    
    // Enter invalid address
    fireEvent.change(firstInput, { target: { value: 'INVALID' } });
    
    const loadButtons = screen.getAllByText('Load');
    fireEvent.click(loadButtons[0]);
    
    expect(mockOnLoad).not.toHaveBeenCalled();
    
    await waitFor(() => {
      expect(screen.getByText('Invalid address')).toBeInTheDocument();
    });
  });

  it('shows success message after loading', async () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} />);
    
    const loadButtons = screen.getAllByText('Load');
    fireEvent.click(loadButtons[0]);
    
    await waitFor(() => {
      expect(screen.getByText(/Loaded at 0x0100/i)).toBeInTheDocument();
    });
  });

  it('disables controls when disabled prop is true', () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} disabled={true} />);
    
    const loadButtons = screen.getAllByText('Load');
    const addressInputs = screen.getAllByPlaceholderText(/100/i);
    
    expect(loadButtons[0]).toBeDisabled();
    expect(addressInputs[0]).toBeDisabled();
  });

  it('displays assembly code for each snippet', () => {
    const mockOnLoad = vi.fn();
    render(<CodeSnippets onLoadSnippet={mockOnLoad} />);
    
    // Check that assembly code is displayed (some instructions appear in multiple snippets)
    expect(screen.getAllByText(/LD A, 5/).length).toBeGreaterThan(0);
    expect(screen.getByText(/ADD A, B/)).toBeInTheDocument();
    expect(screen.getAllByText(/DEC B/).length).toBeGreaterThan(0);
  });
});
