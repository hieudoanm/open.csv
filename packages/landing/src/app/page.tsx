import type { Metadata, NextPage } from 'next';
import CTA from '@/components/molecules/CTA';
import Features from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';
import {
  PiBracketsCurly,
  PiDatabase,
  PiDownloadSimple,
  PiFileCsv,
  PiTerminal,
} from 'react-icons/pi';

export const metadata: Metadata = {
  alternates: { canonical: '/' },
};

const GITHUB = 'https://github.com/hieudoanm/open.csv';

const FEATURES = [
  {
    title: 'CSV & TSV first',
    body: 'inspect, head, stats, query and to-sqlite — delimiter detection, per-column statistics, and SQL over the file without leaving the terminal.',
    icon: PiFileCsv,
  },
  {
    title: 'SQLite round-trips',
    body: 'tables, schema, query, exec, import and export — move data between CSV and SQLite databases in both directions.',
    icon: PiDatabase,
  },
  {
    title: 'JSON everywhere',
    body: 'inspect, stats and sqlite query emit machine-readable JSON, so OpenCSV drops cleanly into scripts and pipelines.',
    icon: PiBracketsCurly,
  },
  {
    title: 'One static binary',
    body: 'A single Rust binary with no runtime dependencies — install once and it works on macOS, Linux and Windows.',
    icon: PiTerminal,
  },
  {
    title: 'Scriptable',
    body: 'Deterministic output and non-zero exit codes on failure — built for Makefiles, CI jobs and shell pipelines.',
    icon: PiBracketsCurly,
  },
  {
    title: 'Free to use',
    body: 'MIT licensed and committed to the repo — vendor it, fork it, or build it from source in seconds.',
    icon: PiDownloadSimple,
  },
];

const DEMO = [
  '$ open-csv csv inspect sales.csv',
  'file:      sales.csv',
  'delimiter: ,',
  'rows:      12,480',
  'columns:   8',
  'header:    date,region,product,units,price,cost,rep,notes',
  '',
  "$ open-csv csv stats sales.csv --json | jq '.columns[].numeric_ratio'",
  '0.75',
  '',
  '$ open-csv csv query sales.csv --sql "SELECT region, SUM(units) AS units FROM sales GROUP BY region"',
  'region    units',
  '--------  -------',
  'EMEA      5,201',
  'NA        4,877',
  'APAC      2,402',
  '',
  '$ open-csv sqlite export sales.db revenue out.csv',
  'exported 12,480 rows → out.csv',
];

const HomePage: NextPage = () => (
  <>
    <Hero
      title={
        <>
          Tables,
          <br />
          <span className="text-primary">queried from the shell</span>
        </>
      }
      description="OpenCSV is a CSV and SQLite toolkit in a single Rust binary — inspect and profile delimited files, run SQL over them, and move data between CSV and SQLite databases without a GUI or a server."
      primary={{ label: 'Get started', href: '/#quickstart' }}
      secondary={{
        label: 'View on GitHub',
        href: GITHUB,
        external: true,
      }}
      stats={[
        { value: '11', label: 'commands' },
        { value: '2', label: 'formats' },
        { value: 'MIT', label: 'licensed' },
      ]}
    >
      <Terminal lines={DEMO} />
    </Hero>

    <section
      id="quickstart"
      className="mx-auto w-full max-w-7xl scroll-mt-20 px-5 py-12">
      <SectionHead
        title="Quickstart"
        description="Install the prebuilt binary, or build from source — then point OpenCSV at a CSV or a .db file."
      />
      <div className="mx-auto grid max-w-4xl gap-6 md:grid-cols-2">
        <div className="card border-base-300 bg-base-100 border p-6">
          <h3 className="text-base-content m-0 mb-2 text-lg">
            Install a release
          </h3>
          <pre className="bg-base-300 overflow-x-auto rounded-lg p-4 font-mono text-sm">
            <code>{`curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.csv/master/scripts/install.sh | sh`}</code>
          </pre>
          <p className="text-base-content/60 mt-3 text-sm">
            Downloads the latest <code>cli-open-csv-*</code> binary for your
            platform into <code>~/.local/bin</code>.
          </p>
        </div>
        <div className="card border-base-300 bg-base-100 border p-6">
          <h3 className="text-base-content m-0 mb-2 text-lg">
            Build from source
          </h3>
          <pre className="bg-base-300 overflow-x-auto rounded-lg p-4 font-mono text-sm">
            <code>{`git clone https://github.com/hieudoanm/open.csv
cd open.csv
cargo build --release -p open-csv-cli
./target/release/open-csv --help`}</code>
          </pre>
          <p className="text-base-content/60 mt-3 text-sm">
            Requires a stable Rust toolchain — no other dependencies.
          </p>
        </div>
      </div>
    </section>

    <Features
      title="Why OpenCSV"
      description="The glue between spreadsheets and SQL — fast, scriptable, and small enough to ship anywhere."
      features={FEATURES}
    />

    <CTA
      title="Ready to query your data?"
      description="Grab the latest release binary, or clone the repo and build it yourself — the whole toolkit is a few hundred lines of Rust."
      primary={{ label: 'Install OpenCSV', href: '/#quickstart' }}
      secondary={{
        label: 'Read the source',
        href: GITHUB,
        external: true,
      }}
    />
  </>
);

export default HomePage;
