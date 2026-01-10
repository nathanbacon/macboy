import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { ControlPanel } from '../ControlPanel';

describe('ControlPanel', () => {
  const defaultProps = {
    onStep: vi.fn(),
    onRun: vi.fn(),
    onPause: vi.fn(),
    onReset: vi.fn(),
    isRunning: false,
    isLoaded: true,
  };

  it('renders all control buttons', () => {
    render(<ControlPanel {...defaultProps} />);
    
    expect(screen.getByText('Step')).toBeInTheDocument();
    expect(screen.getByText('Run')).toBeInTheDocument();
    expect(screen.getByText('Reset')).toBeInTheDocument();
  });

  it('calls onStep when Step button is clicked', async () => {
    const user = userEvent.setup();
    const onStep = vi.fn();
    render(<ControlPanel {...defaultProps} onStep={onStep} />);
    
    await user.click(screen.getByText('Step'));
    expect(onStep).toHaveBeenCalledTimes(1);
  });

  it('calls onRun when Run button is clicked', async () => {
    const user = userEvent.setup();
    const onRun = vi.fn();
    render(<ControlPanel {...defaultProps} onRun={onRun} />);
    
    await user.click(screen.getByText('Run'));
    expect(onRun).toHaveBeenCalledTimes(1);
  });

  it('calls onReset when Reset button is clicked', async () => {
    const user = userEvent.setup();
    const onReset = vi.fn();
    render(<ControlPanel {...defaultProps} onReset={onReset} />);
    
    await user.click(screen.getByText('Reset'));
    expect(onReset).toHaveBeenCalledTimes(1);
  });

  it('shows Pause button when running', () => {
    render(<ControlPanel {...defaultProps} isRunning={true} />);
    
    expect(screen.getByText('Pause')).toBeInTheDocument();
    expect(screen.queryByText('Run')).not.toBeInTheDocument();
  });

  it('calls onPause when Pause button is clicked', async () => {
    const user = userEvent.setup();
    const onPause = vi.fn();
    render(<ControlPanel {...defaultProps} isRunning={true} onPause={onPause} />);
    
    await user.click(screen.getByText('Pause'));
    expect(onPause).toHaveBeenCalledTimes(1);
  });

  it('enables buttons when loaded', () => {
    render(<ControlPanel {...defaultProps} isLoaded={true} />);
    
    const stepButton = screen.getByText('Step').closest('button');
    const runButton = screen.getByText('Run').closest('button');
    const resetButton = screen.getByText('Reset').closest('button');
    
    expect(stepButton).not.toBeDisabled();
    expect(runButton).not.toBeDisabled();
    expect(resetButton).not.toBeDisabled();
  });
});
