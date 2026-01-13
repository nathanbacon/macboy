import { useState } from 'react';
import styled from 'styled-components';

const Container = styled.div`
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px;
  background: #2a2a2a;
  border-radius: 4px;
  max-height: 400px;
  overflow-y: auto;
`;

const Title = styled.h3`
  margin: 0 0 8px 0;
  font-size: 14px;
  font-weight: 600;
  color: #e0e0e0;
`;

const SnippetCard = styled.div`
  background: #1e1e1e;
  border: 1px solid #404040;
  border-radius: 4px;
  padding: 10px;
  transition: border-color 0.2s;

  &:hover {
    border-color: #606060;
  }
`;

const SnippetHeader = styled.div`
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 6px;
`;

const SnippetName = styled.div`
  font-weight: 500;
  color: #e0e0e0;
  font-size: 13px;
`;

const SnippetDescription = styled.div`
  color: #888;
  font-size: 11px;
  margin-bottom: 8px;
  line-height: 1.4;
`;

const SnippetCode = styled.div`
  font-family: 'Courier New', monospace;
  font-size: 11px;
  color: #9cdcfe;
  background: #0d0d0d;
  padding: 6px 8px;
  border-radius: 3px;
  margin-bottom: 8px;
  white-space: pre;
  overflow-x: auto;
`;

const Controls = styled.div`
  display: flex;
  gap: 8px;
  align-items: center;
`;

const AddressInput = styled.input`
  background: #1e1e1e;
  border: 1px solid #404040;
  color: #e0e0e0;
  padding: 4px 8px;
  border-radius: 3px;
  font-size: 11px;
  font-family: 'Courier New', monospace;
  width: 80px;

  &:focus {
    outline: none;
    border-color: #0e639c;
  }
`;

const LoadButton = styled.button`
  background: #0e639c;
  color: white;
  border: none;
  padding: 4px 12px;
  border-radius: 3px;
  cursor: pointer;
  font-size: 11px;
  font-weight: 500;
  transition: background 0.2s;

  &:hover {
    background: #1177bb;
  }

  &:active {
    background: #0d5a8f;
  }

  &:disabled {
    background: #404040;
    cursor: not-allowed;
  }
`;

const StatusMessage = styled.div<{ $isError?: boolean }>`
  font-size: 11px;
  color: ${props => props.$isError ? '#f48771' : '#4ec9b0'};
  margin-top: 4px;
`;

interface CodeSnippet {
  name: string;
  description: string;
  bytes: number[];
  defaultAddress: number;
  assembly: string;
}

const SNIPPETS: CodeSnippet[] = [
  {
    name: 'Add Two Numbers',
    description: 'Load 5 into A, load 3 into B, add B to A. Result in A.',
    bytes: [0x3E, 0x05, 0x06, 0x03, 0x80],
    defaultAddress: 0x0100,
    assembly: `LD A, 5    ; 3E 05
LD B, 3    ; 06 03
ADD A, B   ; 80`
  },
  {
    name: 'Simple Loop (5 iterations)',
    description: 'Load counter into B, decrement B until zero.',
    bytes: [0x06, 0x05, 0x05, 0x20, 0xFD],
    defaultAddress: 0x0100,
    assembly: `LD B, 5    ; 06 05
LOOP:
DEC B      ; 05
JR NZ, LOOP; 20 FD`
  },
  {
    name: 'Copy Byte to Memory',
    description: 'Load 42 into A, store at address 0xC000.',
    bytes: [0x3E, 0x2A, 0x21, 0x00, 0xC0, 0x77],
    defaultAddress: 0x0100,
    assembly: `LD A, $2A  ; 3E 2A
LD HL, $C000; 21 00 C0
LD (HL), A ; 77`
  },
  {
    name: 'Increment Register Loop',
    description: 'Increment A register 10 times.',
    bytes: [0xAF, 0x06, 0x0A, 0x3C, 0x05, 0x20, 0xFC],
    defaultAddress: 0x0100,
    assembly: `XOR A      ; AF (A = 0)
LD B, 10   ; 06 0A
LOOP:
INC A      ; 3C
DEC B      ; 05
JR NZ, LOOP; 20 FC`
  },
  {
    name: '16-bit Math',
    description: 'Add BC to HL (HL = HL + BC).',
    bytes: [0x21, 0x00, 0x10, 0x01, 0x34, 0x12, 0x09],
    defaultAddress: 0x0100,
    assembly: `LD HL, $1000; 21 00 10
LD BC, $1234; 01 34 12
ADD HL, BC ; 09`
  },
  {
    name: 'Conditional Branch',
    description: 'Compare A with 5, jump if equal.',
    bytes: [0x3E, 0x05, 0xFE, 0x05, 0x28, 0x02, 0x3E, 0xFF, 0x3E, 0xAA],
    defaultAddress: 0x0100,
    assembly: `LD A, 5    ; 3E 05
CP 5       ; FE 05
JR Z, SKIP ; 28 02
LD A, $FF  ; 3E FF
SKIP:
LD A, $AA  ; 3E AA`
  },
  {
    name: 'Stack Operations',
    description: 'Push and pop values from stack.',
    bytes: [0x01, 0x34, 0x12, 0xC5, 0x3E, 0xFF, 0xC1],
    defaultAddress: 0x0100,
    assembly: `LD BC, $1234; 01 34 12
PUSH BC    ; C5
LD A, $FF  ; 3E FF
POP BC     ; C1`
  },
  {
    name: 'Bit Manipulation',
    description: 'Set and test bits in register A.',
    bytes: [0x3E, 0x00, 0xCB, 0xE7, 0xCB, 0x47, 0x28, 0x01, 0x3C],
    defaultAddress: 0x0100,
    assembly: `LD A, 0    ; 3E 00
SET 4, A   ; CB E7
BIT 0, A   ; CB 47
JR Z, SKIP ; 28 01
INC A      ; 3C
SKIP:`
  }
];

interface Props {
  onLoadSnippet: (bytes: Uint8Array, address: number) => void;
  disabled?: boolean;
}

export function CodeSnippets({ onLoadSnippet, disabled }: Props) {
  const [addresses, setAddresses] = useState<Record<number, string>>(
    Object.fromEntries(SNIPPETS.map((s, i) => [i, s.defaultAddress.toString(16).toUpperCase()]))
  );
  const [statusMessages, setStatusMessages] = useState<Record<number, { text: string; isError: boolean }>>({});

  const handleAddressChange = (index: number, value: string) => {
    setAddresses(prev => ({ ...prev, [index]: value }));
  };

  const handleLoad = (snippet: CodeSnippet, index: number) => {
    const addressStr = addresses[index] || snippet.defaultAddress.toString(16);
    const address = parseInt(addressStr, 16);

    if (isNaN(address) || address < 0 || address > 0xFFFF) {
      setStatusMessages(prev => ({
        ...prev,
        [index]: { text: 'Invalid address', isError: true }
      }));
      setTimeout(() => {
        setStatusMessages(prev => {
          const newMessages = { ...prev };
          delete newMessages[index];
          return newMessages;
        });
      }, 3000);
      return;
    }

    try {
      onLoadSnippet(new Uint8Array(snippet.bytes), address);
      setStatusMessages(prev => ({
        ...prev,
        [index]: { text: `Loaded at 0x${address.toString(16).toUpperCase().padStart(4, '0')}`, isError: false }
      }));
      setTimeout(() => {
        setStatusMessages(prev => {
          const newMessages = { ...prev };
          delete newMessages[index];
          return newMessages;
        });
      }, 3000);
    } catch (err) {
      setStatusMessages(prev => ({
        ...prev,
        [index]: { text: err instanceof Error ? err.message : 'Load failed', isError: true }
      }));
      setTimeout(() => {
        setStatusMessages(prev => {
          const newMessages = { ...prev };
          delete newMessages[index];
          return newMessages;
        });
      }, 3000);
    }
  };

  return (
    <Container>
      <Title>Code Snippets</Title>
      {SNIPPETS.map((snippet, index) => (
        <SnippetCard key={index}>
          <SnippetHeader>
            <SnippetName>{snippet.name}</SnippetName>
          </SnippetHeader>
          <SnippetDescription>{snippet.description}</SnippetDescription>
          <SnippetCode>{snippet.assembly}</SnippetCode>
          <Controls>
            <span style={{ fontSize: '11px', color: '#888' }}>0x</span>
            <AddressInput
              type="text"
              value={addresses[index] || ''}
              onChange={(e) => handleAddressChange(index, e.target.value)}
              placeholder={snippet.defaultAddress.toString(16).toUpperCase()}
              disabled={disabled}
            />
            <LoadButton
              onClick={() => handleLoad(snippet, index)}
              disabled={disabled}
            >
              Load
            </LoadButton>
          </Controls>
          {statusMessages[index] && (
            <StatusMessage $isError={statusMessages[index].isError}>
              {statusMessages[index].text}
            </StatusMessage>
          )}
        </SnippetCard>
      ))}
    </Container>
  );
}
