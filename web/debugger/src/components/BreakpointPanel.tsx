import { useState } from 'react';
import styled from 'styled-components';

const Panel = styled.section`
  background: var(--bg-secondary);
  border-radius: 4px;
  padding: 12px;
`;

const InputGroup = styled.div`
  display: flex;
  gap: 8px;
  margin-bottom: 8px;
  
  input {
    flex: 1;
    font-family: monospace;
    padding: 6px 8px;
    background: var(--bg-tertiary);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text-primary);
    
    &:focus {
      outline: none;
      border-color: var(--accent-primary);
    }
  }
  
  button {
    padding: 6px 12px;
    background: var(--accent-primary);
    border: none;
    border-radius: 4px;
    color: white;
    cursor: pointer;
    font-size: 12px;
    
    &:hover {
      opacity: 0.9;
    }
  }
`;

const BreakpointList = styled.ul`
  list-style: none;
  padding: 0;
  margin: 0;
  max-height: 150px;
  overflow-y: auto;
`;

const BreakpointItem = styled.li`
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 6px 8px;
  margin-bottom: 4px;
  background: var(--bg-tertiary);
  border-radius: 4px;
  font-family: monospace;
  font-size: 13px;
  
  button {
    background: var(--error);
    border: none;
    border-radius: 2px;
    color: white;
    padding: 2px 8px;
    cursor: pointer;
    font-size: 11px;
    
    &:hover {
      opacity: 0.9;
    }
  }
`;

interface Props {
  breakpoints: number[];
  onAdd: (address: number) => void;
  onRemove: (address: number) => void;
  onClear: () => void;
}

export function BreakpointPanel({ breakpoints, onAdd, onRemove, onClear }: Props) {
  const [input, setInput] = useState('');
  
  const handleAdd = () => {
    const addr = parseInt(input, 16);
    if (!isNaN(addr) && addr >= 0 && addr <= 0xFFFF) {
      onAdd(addr);
      setInput('');
    }
  };
  
  return (
    <Panel>
      <h3>Breakpoints</h3>
      <InputGroup>
        <input
          value={input}
          onChange={e => setInput(e.target.value)}
          onKeyDown={e => e.key === 'Enter' && handleAdd()}
          placeholder="Address (hex)"
        />
        <button onClick={handleAdd}>Add</button>
      </InputGroup>
      
      {breakpoints.length > 0 && (
        <button 
          onClick={onClear}
          style={{ 
            marginBottom: '8px',
            padding: '4px 8px',
            background: 'var(--error)',
            border: 'none',
            borderRadius: '4px',
            color: 'white',
            cursor: 'pointer',
            fontSize: '11px'
          }}
        >
          Clear All
        </button>
      )}
      
      <BreakpointList>
        {breakpoints.length === 0 ? (
          <li style={{ color: 'var(--text-secondary)', padding: 8 }}>No breakpoints</li>
        ) : (
          breakpoints.map(addr => (
            <BreakpointItem key={addr}>
              <span>{addr.toString(16).toUpperCase().padStart(4, '0')}</span>
              <button onClick={() => onRemove(addr)}>Remove</button>
            </BreakpointItem>
          ))
        )}
      </BreakpointList>
    </Panel>
  );
}
