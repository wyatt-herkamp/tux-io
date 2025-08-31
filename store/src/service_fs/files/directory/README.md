## Directory File
Encoding is done a lot like the file format described in tux-io-encoding
### File Head

| Name              | Size Or Type | Note |
| -------------     | ---- | ------ |
| Magic Value       | 3 bytes | A byte array of b'TUX' or [0x54, 0x55, 0x58] |
| Version           | 1 byte  | Currently 0 |
| Build Time        | Full DateTime  | Starting Byte for the tags. This includes the size of the ObjectHeader if set to 0 no tags |
| Number of Entries | 8 bytes (u64)  | Number of entries in the directory |
| Start of Entries  | 8 bytes (u64)  | Starting byte of the entries. This includes the size of the header. |


