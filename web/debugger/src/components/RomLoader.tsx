import { useRef } from 'react';
import styled from 'styled-components';
import type { CartridgeInfo } from '../types/emulator';

const Container = styled.div`
  display: flex;
  align-items: center;
  gap: 12px;
`;

const FileInput = styled.input`
  display: none;
`;

const Button = styled.button`
  padding: 8px 16px;
  background: var(--accent-primary);
  border: none;
  border-radius: 4px;
  color: white;
  font-weight: 500;
  cursor: pointer;
  
  &:hover {
    opacity: 0.9;
  }
`;

const Info = styled.div`
  font-size: 14px;
  
  .title {
    font-weight: 600;
    color: var(--accent-primary);
  }
  
  .details {
    color: var(--text-secondary);
    font-size: 12px;
  }
`;

interface Props {
  onLoad: (file: File) => void;
  cartridgeInfo: CartridgeInfo | null;
}

export function RomLoader({ onLoad, cartridgeInfo }: Props) {
  const inputRef = useRef<HTMLInputElement>(null);
  
  const handleClick = () => {
    inputRef.current?.click();
  };
  
  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (file) {
      onLoad(file);
    }
  };
  
  return (
    <Container>
      <FileInput
        ref={inputRef}
        type="file"
        accept=".gb,.gbc"
        onChange={handleChange}
      />
      <Button onClick={handleClick}>Load ROM</Button>
      {cartridgeInfo && (
        <Info>
          <div className="title">{cartridgeInfo.title}</div>
          <div className="details">
            {cartridgeInfo.mbc_type} • ROM: {(cartridgeInfo.rom_size / 1024).toFixed(0)}KB
            {cartridgeInfo.ram_size > 0 && ` • RAM: ${(cartridgeInfo.ram_size / 1024).toFixed(0)}KB`}
            {!cartridgeInfo.checksum_valid && ' • ⚠️ Invalid checksum'}
          </div>
        </Info>
      )}
    </Container>
  );
}
