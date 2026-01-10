import { useState, useCallback, useEffect } from 'react';
import { FixedSizeList as List } from 'react-window';
import AutoSizer from 'react-virtualized-auto-sizer';
import styled from 'styled-components';
import type { MemoryRegion } from '../types/emulator';

const Container = styled.section`
  background: var(--bg-secondary);
  border-radius: 4px;
  padding: 12px;
  height: 100%;
  display: flex;
  flex-direction: column;
`;

const AddressInput = styled.div`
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
    
    &:hover {
      opacity: 0.9;
    }
  }
`;

const MemoryRow = styled.div`
  display: flex;
  font-family: 'JetBrains Mono', 'Courier New', monospace;
  font-size: 12px;
  line-height: 20px;
  
  .address { 
    color: var(--text-secondary); 
    width: 50px;
    margin-right: 12px;
  }
  .bytes { 
    flex: 1;
    display: flex;
    gap: 8px;
  }
  .byte { 
    display: inline-block; 
    width: 20px; 
    text-align: center;
    &:hover { 
      background: var(--bg-tertiary); 
      cursor: pointer;
    }
  }
  .ascii { 
    color: var(--text-secondary); 
    margin-left: 12px;
  }
`;

interface Props {
  getMemory: (address: number, length: number) => MemoryRegion | null;
}

export function MemoryViewer({ getMemory }: Props) {
  const [baseAddress, setBaseAddress] = useState(0);
  const [addressInput, setAddressInput] = useState('0000');
  
  const BYTES_PER_ROW = 8;
  const TOTAL_ROWS = 256; // View 2KB at a time
  
  const [memory, setMemory] = useState<MemoryRegion | null>(null);
  
  useEffect(() => {
    const mem = getMemory(baseAddress, BYTES_PER_ROW * TOTAL_ROWS);
    setMemory(mem);
  }, [baseAddress, getMemory]);
  
  const handleGo = () => {
    const addr = parseInt(addressInput, 16);
    if (!isNaN(addr)) {
      setBaseAddress(addr & 0xFFFF);
    }
  };

  const Row = useCallback(({ index, style }: { index: number; style: React.CSSProperties }) => {
    if (!memory) return null;
    
    const rowAddr = baseAddress + index * BYTES_PER_ROW;
    const offset = index * BYTES_PER_ROW;
    const bytes = memory.data.slice(offset, offset + BYTES_PER_ROW);
    
    const ascii = Array.from(bytes)
      .map(b => (b >= 32 && b < 127) ? String.fromCharCode(b) : '.')
      .join('');

    return (
      <MemoryRow style={style}>
        <span className="address">{rowAddr.toString(16).toUpperCase().padStart(4, '0')}</span>
        <span className="bytes">
          {Array.from(bytes).map((b, i) => (
            <span key={i} className="byte">{b.toString(16).toUpperCase().padStart(2, '0')}</span>
          ))}
        </span>
        <span className="ascii">{ascii}</span>
      </MemoryRow>
    );
  }, [memory, baseAddress]);

  return (
    <Container>
      <h3>Memory</h3>
      <AddressInput>
        <input 
          value={addressInput}
          onChange={e => setAddressInput(e.target.value)}
          onKeyDown={e => e.key === 'Enter' && handleGo()}
          placeholder="Address (hex)"
        />
        <button onClick={handleGo}>Go</button>
      </AddressInput>
      
      <div style={{ flex: 1 }}>
        <AutoSizer>
          {({ height, width }) => (
            <List
              height={height}
              width={width}
              itemCount={TOTAL_ROWS}
              itemSize={20}
            >
              {Row}
            </List>
          )}
        </AutoSizer>
      </div>
    </Container>
  );
}
