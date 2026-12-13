import type { Metadata } from 'next';
import type { FC } from 'react';

import {
  PiAppleLogo,
  PiCode,
  PiFileCsv,
  PiLinuxLogo,
  PiPuzzlePiece,
  PiTerminal,
  PiWindowsLogo,
} from 'react-icons/pi';

import { SiJetbrains } from 'react-icons/si';
import DownloadsTemplate from '@/components/templates/DownloadsTemplate';
import type { DownloadCell } from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download the OpenCSV CLI for macOS, Windows, and Linux, plus CSV/SQLite editor extensions for VS Code, Zed and JetBrains.',
  alternates: { canonical: '/downloads/' },
};

const GITHUB = 'https://github.com/hieudoanm/open.csv';
const RELEASES = `${GITHUB}/releases/latest/download`;
const RELEASE_PAGE = `${GITHUB}/releases/latest`;
const INSTALL_SH = `curl -fsSL ${GITHUB}/raw/master/scripts/install.sh | sh`;

const CLI: DownloadCell[] = [
  {
    name: 'macOS (Silicon)',
    icon: PiAppleLogo,
    desc: 'Apple Silicon Macs — M1 and later.',
    assets: [
      {
        label: 'Apple Silicon',
        href: `${RELEASES}/cli-open-csv-aarch64-apple-darwin`,
      },
    ],
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Intel-based Macs.',
    assets: [
      { label: 'Intel', href: `${RELEASES}/cli-open-csv-x86_64-apple-darwin` },
    ],
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 GNU/Linux distributions.',
    assets: [
      {
        label: 'x86_64',
        href: `${RELEASES}/cli-open-csv-x86_64-unknown-linux-gnu`,
      },
      {
        label: 'ARM64',
        href: `${RELEASES}/cli-open-csv-aarch64-unknown-linux-gnu`,
      },
    ],
  },
  {
    name: 'Windows',
    icon: PiWindowsLogo,
    desc: 'Windows 10/11, x86_64.',
    assets: [
      {
        label: '.exe',
        href: `${RELEASES}/cli-open-csv-x86_64-pc-windows-msvc.exe`,
      },
      {
        label: 'ARM64 (.exe)',
        href: `${RELEASES}/cli-open-csv-aarch64-pc-windows-msvc.exe`,
      },
    ],
  },
];

const EDITOR_EXT: DownloadCell[] = [
  {
    name: 'VS Code',
    icon: PiCode,
    desc: 'Rainbow column highlighting, CSV inspect/stats and SQLite commands — a Rainbow CSV / Edit CSV replacement.',
    assets: [
      {
        label: 'VS Code (.vsix)',
        href: `${RELEASES}/extension-vscode-open-csv.vsix`,
      },
    ],
  },
  {
    name: 'Zed',
    icon: PiTerminal,
    desc: 'Zed editor extension — CSV inspect, head and stats slash commands.',
    assets: [
      {
        label: 'Zed (.tar.gz)',
        href: `${RELEASES}/extension-zed-open-csv.tar.gz`,
      },
    ],
  },
  {
    name: 'JetBrains',
    icon: SiJetbrains,
    desc: 'IntelliJ Platform plugin for JetBrains IDEs — CSV/SQLite actions via the OpenCSV CLI.',
    assets: [
      {
        // Versioned asset name — bump together with pluginVersion in
        // packages/extensions/editors/jetbrains/gradle.properties.
        label: 'JetBrains (.zip)',
        href: `${RELEASES}/open-csv-jetbrains-0.0.1.zip`,
      },
    ],
  },
];

const WEB_EDITORS: DownloadCell[] = [
  {
    name: 'Lite editor',
    icon: PiFileCsv,
    desc: 'Single-grid CSV/TSV editor — open, edit, export. Runs in the browser, no install.',
    assets: [{ label: 'Open lite editor', href: '/editors/lite/' }],
  },
  {
    name: 'Full editor',
    icon: PiFileCsv,
    desc: 'Multi-sheet workbook with formulas, filters, comments and XLSX export.',
    assets: [{ label: 'Open full editor', href: '/editors/full/' }],
  },
];

const Downloads: FC = () => (
  <DownloadsTemplate
    title="Download OpenCSV"
    tagline="CSV & SQLite toolkit in one Rust binary — plus editor extensions and browser editors."
    releaseUrl={RELEASE_PAGE}
    sections={[
      { icon: PiTerminal, title: 'CLI', cells: CLI, dropdown: true },
      { icon: PiPuzzlePiece, title: 'Editors Extensions', cells: EDITOR_EXT },
      { icon: PiFileCsv, title: 'Web Editors', cells: WEB_EDITORS },
    ]}
    panels={[
      {
        icon: PiTerminal,
        title: 'Install from source',
        body: (
          <>
            OpenCSV builds locally with your Rust toolchain — the script
            clones the repository and runs{' '}
            <code>cargo install --path crates/open-csv-cli</code>. Requires{' '}
            <a href="https://rustup.rs" className="text-primary">
              rustup
            </a>
            .
          </>
        ),
        command: INSTALL_SH,
      },
    ]}
  />
);

export default Downloads;
