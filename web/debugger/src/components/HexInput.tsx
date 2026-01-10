import { useState } from 'react';
import styled from 'styled-components';

const Container = styled.div`
  background: var(--bg-secondary);
  border-radius: 4px;
  padding: 12px;
  display: flex;
  gap: 8px;
  align-items: flex-start;
`;

const TextArea = styled.textarea`
  flex: 1;
  font-family: 'JetBrains Mono', 'Courier New', monospace;
  font-size: 13px;
  padding: 8px;
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: 4px;
  color: var(--text-primary);
  resize: vertical;
  min-height: 60px;
  
  &:focus {
    outline: none;
    border-color: var(--accent-primary);
  }
  
  &::placeholder {
    color: var(--text-secondary);
  }
`;

const Button = styled.button`
  padding: 8px 16px;
  background: var(--accent-primary);
  border: none;
  border-radius: 4px;
  color: white;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  
  &:hover {
    opacity: 0.9;
  }
`;

interface Props {
  onLoad: (hex: string, address?: number) => void;
}

export function HexInput({ onLoad }: Props) {
  const [hex, setHex] = useState('');
  
  const handleLoad = () => {
    if (hex.trim()) {
      onLoad(hex, 0x0100);
      setHex('');
    }
  };
  
  return (
    <Container>
      <TextArea
        value={hex}
        onChange={e => setHex(e.target.value)}
        placeholder="Enter hex opcodes: 3E 42 06 10 80 00 76"
        onKeyDown={e => {
          if (e.key === 'Enter' && e.ctrlKey) {
            e.preventDefault();
            handleLoad();
          }
        }}
      />
      <Button onClick={handleLoad}>Load Instructions</Button>
    </Container>
  );
}
