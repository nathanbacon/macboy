import styled from 'styled-components';

const Panel = styled.section`
  background: var(--bg-secondary);
  border-radius: 4px;
  padding: 12px;
`;

const ButtonGroup = styled.div`
  display: flex;
  flex-direction: column;
  gap: 8px;
`;

const Button = styled.button<{ $variant?: 'primary' | 'danger' }>`
  padding: 8px 16px;
  border: none;
  border-radius: 4px;
  background: ${p => p.$variant === 'danger' ? 'var(--error)' : 'var(--accent-primary)'};
  color: white;
  font-weight: 500;
  cursor: pointer;
  transition: opacity 0.2s;

  &:hover {
    opacity: 0.9;
  }

  &:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
`;

const Shortcut = styled.span`
  float: right;
  font-size: 11px;
  opacity: 0.7;
`;

interface Props {
  onStep: () => void;
  onRun: () => void;
  onPause: () => void;
  onReset: () => void;
  isRunning: boolean;
}

export function ControlPanel({ onStep, onRun, onPause, onReset, isRunning }: Props) {
  return (
    <Panel>
      <h3>Controls</h3>
      <ButtonGroup>
        <Button onClick={onStep} disabled={isRunning}>
          Step <Shortcut>F10</Shortcut>
        </Button>
        {!isRunning ? (
          <Button onClick={onRun}>
            Run <Shortcut>F5</Shortcut>
          </Button>
        ) : (
          <Button onClick={onPause} $variant="danger">
            Pause
          </Button>
        )}
        <Button onClick={onReset}>Reset</Button>
      </ButtonGroup>
    </Panel>
  );
}
