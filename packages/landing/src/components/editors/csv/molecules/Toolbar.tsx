'use client';

import { FC, useRef } from 'react';
import Link from 'next/link';
import {
  FiAlignCenter,
  FiAlignLeft,
  FiAlignRight,
  FiArrowDown,
  FiArrowLeft,
  FiArrowRight,
  FiArrowUp,
  FiDownload,
  FiFilePlus,
  FiFilter,
  FiHelpCircle,
  FiMessageSquare,
  FiPlus,
  FiPrinter,
  FiSearch,
  FiTrash2,
  FiUpload,
} from 'react-icons/fi';
import { NUMBER_FORMAT_OPTIONS } from '@/lib/editors/csv/format';
import type {
  Alignment,
  ExportFormat,
  FreezeMode,
  NumberFormat,
} from '@/lib/editors/csv/types';

interface ToolbarProps {
  canUndo: boolean;
  canRedo: boolean;
  onUndo: () => void;
  onRedo: () => void;
  onNew: () => void;
  onImport: (text: string) => void;
  onExport: (format: ExportFormat) => void;
  onExportSplit: () => void;
  onPrint: () => void;
  onAddRow: () => void;
  onAddColumn: () => void;
  onDeleteRow: () => void;
  onDeleteColumn: () => void;
  onMoveRow: (direction: 'up' | 'down') => void;
  onMoveColumn: (direction: 'left' | 'right') => void;
  onSort: (direction: 'asc' | 'desc') => void;
  onToggleFilter: () => void;
  filterActive: boolean;
  onToggleFind: () => void;
  findOpen: boolean;
  onToggleComment: () => void;
  canComment: boolean;
  freezeMode: FreezeMode;
  onSetFreeze: (mode: FreezeMode) => void;
  onOpenShortcuts: () => void;
  activeCellLabel: string;
  activeFormat: NumberFormat;
  activeAlignment: Alignment;
  onFormatChange: (format: NumberFormat) => void;
  onAlignmentChange: (alignment: Alignment) => void;
}

const buttonClass = 'btn btn-ghost btn-sm gap-1 font-normal';

const Toolbar: FC<ToolbarProps> = ({
  canUndo,
  canRedo,
  onUndo,
  onRedo,
  onNew,
  onImport,
  onExport,
  onExportSplit,
  onPrint,
  onAddRow,
  onAddColumn,
  onDeleteRow,
  onDeleteColumn,
  onMoveRow,
  onMoveColumn,
  onSort,
  onToggleFilter,
  filterActive,
  onToggleFind,
  findOpen,
  onToggleComment,
  canComment,
  freezeMode,
  onSetFreeze,
  onOpenShortcuts,
  activeCellLabel,
  activeFormat,
  activeAlignment,
  onFormatChange,
  onAlignmentChange,
}) => {
  const fileInput = useRef<HTMLInputElement>(null);
  const exportSelect = useRef<HTMLSelectElement>(null);

  const handleFile = async (file: File | undefined): Promise<void> => {
    if (!file) return;
    onImport(await file.text());
  };

  return (
    <div className="no-print border-base-300 bg-base-200 flex flex-wrap items-center gap-1 border-b px-2 py-1.5">
      <button className={buttonClass} onClick={onUndo} disabled={!canUndo}>
        <FiArrowLeft /> Undo
      </button>
      <button className={buttonClass} onClick={onRedo} disabled={!canRedo}>
        <FiArrowRight /> Redo
      </button>
      <span className="bg-base-300 mx-1 h-6 w-px" />
      <button className={buttonClass} onClick={onNew}>
        <FiFilePlus /> New
      </button>
      <button
        className={buttonClass}
        onClick={() => fileInput.current?.click()}>
        <FiUpload /> Import
      </button>
      <input
        ref={fileInput}
        aria-label="Import CSV file"
        accept=".csv,.tsv,.xml,text/csv,text/tab-separated-values,application/xml"
        className="hidden"
        type="file"
        onChange={(event) => {
          void handleFile(event.target.files?.[0]);
          event.target.value = '';
        }}
      />
      <select
        ref={exportSelect}
        aria-label="Export as"
        className="select select-ghost select-sm w-24 font-normal"
        onChange={(event) => {
          const value = event.target.value;
          if (!value) return;
          if (value === 'split-csv') onExportSplit();
          else onExport(value as ExportFormat);
          if (exportSelect.current) exportSelect.current.value = '';
        }}>
        <option value="">Export</option>
        {(['csv', 'tsv', 'json', 'html', 'xml', 'xlsx'] as ExportFormat[]).map(
          (format) => (
            <option key={format} value={format}>
              .{format}
            </option>
          )
        )}
        <option value="split-csv">split .csv</option>
      </select>
      <button className={buttonClass} onClick={onPrint}>
        <FiPrinter /> Print
      </button>
      <span className="bg-base-300 mx-1 h-6 w-px" />
      <button className={buttonClass} onClick={onAddRow}>
        <FiPlus /> Add row
      </button>
      <button className={buttonClass} onClick={onAddColumn}>
        <FiPlus /> Add column
      </button>
      <button className={buttonClass} onClick={onDeleteRow}>
        <FiTrash2 /> Delete row
      </button>
      <button className={buttonClass} onClick={onDeleteColumn}>
        <FiTrash2 /> Delete column
      </button>
      <button
        aria-label="Move row up"
        className={buttonClass}
        onClick={() => onMoveRow('up')}>
        <FiArrowUp /> Row ↑
      </button>
      <button
        aria-label="Move row down"
        className={buttonClass}
        onClick={() => onMoveRow('down')}>
        <FiArrowDown /> Row ↓
      </button>
      <button
        aria-label="Move column left"
        className={buttonClass}
        onClick={() => onMoveColumn('left')}>
        <FiArrowLeft /> Col ←
      </button>
      <button
        aria-label="Move column right"
        className={buttonClass}
        onClick={() => onMoveColumn('right')}>
        <FiArrowRight /> Col →
      </button>
      <span className="bg-base-300 mx-1 h-6 w-px" />
      <button
        className={buttonClass}
        onClick={() => onSort('asc')}
        title={`Sort column ${activeCellLabel} A to Z`}>
        <FiArrowDown /> A→Z
      </button>
      <button
        className={buttonClass}
        onClick={() => onSort('desc')}
        title={`Sort column ${activeCellLabel} Z to A`}>
        <FiArrowUp /> Z→A
      </button>
      <button
        className={`${buttonClass} ${filterActive ? 'btn-active' : ''}`}
        onClick={onToggleFilter}>
        <FiFilter /> Filter
      </button>
      <button
        className={`${buttonClass} ${findOpen ? 'btn-active' : ''}`}
        onClick={onToggleFind}>
        <FiSearch /> Find
      </button>
      <button
        className={buttonClass}
        disabled={!canComment}
        onClick={onToggleComment}>
        <FiMessageSquare /> Comment
      </button>
      <span className="bg-base-300 mx-1 h-6 w-px" />
      <select
        aria-label="Number format"
        className="select select-ghost select-sm w-28 font-normal"
        value={activeFormat}
        onChange={(event) =>
          onFormatChange(event.target.value as NumberFormat)
        }>
        {NUMBER_FORMAT_OPTIONS.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
      <div
        aria-label="Alignment"
        className="flex items-center gap-1"
        role="group">
        {(['left', 'center', 'right'] as Alignment[]).map((alignment) => {
          const Icon =
            alignment === 'left'
              ? FiAlignLeft
              : alignment === 'center'
                ? FiAlignCenter
                : FiAlignRight;
          return (
            <button
              key={alignment}
              aria-label={`Align ${alignment}`}
              aria-pressed={activeAlignment === alignment}
              className={`${buttonClass} ${activeAlignment === alignment ? 'btn-active' : ''}`}
              onClick={() => onAlignmentChange(alignment)}>
              <Icon />
            </button>
          );
        })}
      </div>
      <select
        aria-label="Freeze panes"
        className="select select-ghost select-sm w-24 font-normal"
        value={freezeMode}
        onChange={(event) => onSetFreeze(event.target.value as FreezeMode)}>
        <option value="none">Freeze: none</option>
        <option value="row">Freeze top row</option>
        <option value="col">Freeze first col</option>
        <option value="both">Freeze both</option>
      </select>
      <span className="bg-base-300 mx-1 h-6 w-px" />
      <button
        className={buttonClass}
        onClick={onOpenShortcuts}
        aria-label="Keyboard shortcuts">
        <FiHelpCircle />
      </button>
      <Link
        href="/apps/office/downloads"
        className={buttonClass}
        aria-label="Downloads">
        <FiDownload />
        Downloads
      </Link>
    </div>
  );
};

export default Toolbar;
