export interface FileEntry {
  contents: string;
  permissions: string;
}

export const files: Record<string, FileEntry> = {
  'README.md': {
    contents: `
This site is pure HTML+CSS, no JavaScript.<br />
Click the sigil above to open the guestbook.
`,
    permissions: '-rw-rw-r--'
  },
  '.somefile.txt': {
    contents: 'TODO: implement CTF in my own page here!',
    permissions: '-r--r--r--'
  }
};
