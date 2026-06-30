import { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

type ToolRole =
  | 'default_full_decompiler'
  | 'optional_full_decompiler'
  | 'fast_smali_decompiler'
  | 'repackaging';

type ToolInfo = {
  id: string;
  display_name: string;
  relative_path: string;
  available: boolean;
  role: ToolRole;
};

type DecompileModeInfo = {
  id: string;
  display_name: string;
  description: string;
};

type EnvironmentInfo = {
  app_version: string;
  workspace_root: string;
  tool_dir: string;
  tools: ToolInfo[];
  decompile_modes: DecompileModeInfo[];
};

type HashMode = 'never' | 'changed_candidates' | 'all';
type DiffStatus = 'added' | 'deleted' | 'changed' | 'unchanged' | 'moved_or_renamed_candidate' | 'error';
type EntryKind = 'file' | 'directory' | 'symlink' | 'other';

type FileEntry = {
  relative_path: string;
  absolute_path: string;
  size: number;
  modified_unix_ms: number | null;
  kind: EntryKind;
  content_hash: string | null;
};

type PathDiff = {
  relative_path: string;
  status: DiffStatus;
  left: FileEntry | null;
  right: FileEntry | null;
};

type CompareSummary = {
  added: number;
  deleted: number;
  changed: number;
  unchanged: number;
  moved_or_renamed_candidates: number;
  total_results: number;
};

type CompareResult = {
  left_root: string;
  right_root: string;
  summary: CompareSummary;
  results: PathDiff[];
};

type LogEntry = {
  level: 'info' | 'error';
  message: string;
};

const roleLabels: Record<ToolRole, string> = {
  default_full_decompiler: '기본 전체 디컴파일',
  optional_full_decompiler: '대체 전체 디컴파일',
  fast_smali_decompiler: '빠른 smali-only',
  repackaging: '리패키징',
};

const statusLabels: Record<DiffStatus, string> = {
  added: '추가',
  deleted: '삭제',
  changed: '변경',
  unchanged: '동일',
  moved_or_renamed_candidate: '이동 후보',
  error: '오류',
};

const hashModeLabels: Record<HashMode, string> = {
  changed_candidates: '변경 후보',
  all: '전체 hash',
  never: 'metadata',
};

const filters: Array<DiffStatus | 'all'> = ['all', 'changed', 'added', 'deleted', 'unchanged'];

export function App() {
  const [environment, setEnvironment] = useState<EnvironmentInfo | null>(null);
  const [leftPath, setLeftPath] = useState('');
  const [rightPath, setRightPath] = useState('');
  const [hashMode, setHashMode] = useState<HashMode>('changed_candidates');
  const [includeUnchanged, setIncludeUnchanged] = useState(false);
  const [activeFilter, setActiveFilter] = useState<DiffStatus | 'all'>('all');
  const [compareResult, setCompareResult] = useState<CompareResult | null>(null);
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [isRunning, setIsRunning] = useState(false);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setLogs([{ level: 'info', message: '브라우저 preview 모드입니다. Backend command는 Tauri 앱에서 실행됩니다.' }]);
      return;
    }

    invoke<EnvironmentInfo>('environment_info')
      .then(setEnvironment)
      .catch((reason: unknown) => {
        setError(toMessage(reason));
      });
  }, []);

  const filteredResults = useMemo(() => {
    if (!compareResult) {
      return [];
    }
    if (activeFilter === 'all') {
      return compareResult.results;
    }
    return compareResult.results.filter((result) => result.status === activeFilter);
  }, [activeFilter, compareResult]);

  const selectedDiff = useMemo(() => {
    if (!compareResult || !selectedPath) {
      return null;
    }
    return compareResult.results.find((result) => result.relative_path === selectedPath) ?? null;
  }, [compareResult, selectedPath]);

  const canCompare = leftPath.length > 0 && rightPath.length > 0 && !isRunning;

  async function selectFolder(side: 'left' | 'right') {
    if (!isTauriRuntime()) {
      setLogs((current) => [
        ...current,
        { level: 'error', message: '폴더 선택은 Tauri 앱 실행 환경에서 사용할 수 있습니다.' },
      ]);
      return;
    }

    const selected = await open({
      directory: true,
      multiple: false,
      title: side === 'left' ? 'Left 폴더 선택' : 'Right 폴더 선택',
    });
    if (typeof selected !== 'string') {
      return;
    }
    if (side === 'left') {
      setLeftPath(selected);
    } else {
      setRightPath(selected);
    }
  }

  async function runCompare() {
    if (!canCompare) {
      return;
    }
    if (!isTauriRuntime()) {
      setLogs((current) => [
        ...current,
        { level: 'error', message: '비교 실행은 Tauri 앱 실행 환경에서 사용할 수 있습니다.' },
      ]);
      return;
    }

    setIsRunning(true);
    setError(null);
    setSelectedPath(null);
    setLogs([{ level: 'info', message: '폴더 비교 시작' }]);

    try {
      const result = await invoke<CompareResult>('compare_folders', {
        options: {
          left_root: leftPath,
          right_root: rightPath,
          scan: {
            include_hidden: true,
            follow_symlinks: false,
            hash_mode: hashMode,
          },
          include_unchanged: includeUnchanged,
        },
      });
      setCompareResult(result);
      setLogs((current) => [
        ...current,
        { level: 'info', message: `비교 완료: 결과 ${result.summary.total_results}개` },
      ]);
    } catch (reason) {
      const message = toMessage(reason);
      setError(message);
      setLogs((current) => [...current, { level: 'error', message }]);
    } finally {
      setIsRunning(false);
    }
  }

  return (
    <main className="workspace">
      <header className="topbar">
        <div>
          <h1>ApkDiff</h1>
          <p>APK 디컴파일 결과를 빠르게 비교하는 작업 공간</p>
        </div>
        <span className="version">v{environment?.app_version ?? '0.1.0'}</span>
      </header>

      <section className="inputs" aria-label="비교 입력">
        <PathPicker label="Left 폴더" path={leftPath} onSelect={() => selectFolder('left')} />
        <PathPicker label="Right 폴더" path={rightPath} onSelect={() => selectFolder('right')} />
      </section>

      <section className="options" aria-label="비교 옵션">
        <div>
          <span className="option-label">Hash 정책</span>
          <div className="segmented">
            {(Object.keys(hashModeLabels) as HashMode[]).map((mode) => (
              <button
                type="button"
                key={mode}
                className={hashMode === mode ? 'active' : ''}
                onClick={() => setHashMode(mode)}
              >
                {hashModeLabels[mode]}
              </button>
            ))}
          </div>
        </div>
        <label className="checkbox">
          <input
            type="checkbox"
            checked={includeUnchanged}
            onChange={(event) => setIncludeUnchanged(event.currentTarget.checked)}
          />
          unchanged 포함
        </label>
        <button type="button" className="primary-action" disabled={!canCompare} onClick={runCompare}>
          {isRunning ? '비교 중' : '비교 실행'}
        </button>
      </section>

      <section className="content-grid">
        <aside className="result-list" aria-label="비교 결과">
          <div className="panel-header">
            <strong>결과</strong>
            <span>{compareResult ? `${filteredResults.length}개 표시` : '대기 중'}</span>
          </div>
          <StatusFilters
            activeFilter={activeFilter}
            summary={compareResult?.summary ?? null}
            onChange={setActiveFilter}
          />
          <ResultList
            results={filteredResults}
            selectedPath={selectedPath}
            onSelect={setSelectedPath}
          />
        </aside>

        <section className="details" aria-label="상세 정보">
          <div className="panel-header">
            <strong>상세</strong>
            <span>{selectedDiff ? statusLabels[selectedDiff.status] : '선택 대기'}</span>
          </div>
          {error ? <p className="error">{error}</p> : null}
          <SummaryPanel summary={compareResult?.summary ?? null} />
          <SelectedDiffPanel diff={selectedDiff} />
          <LogPanel logs={logs} />
          {environment ? <EnvironmentPanel environment={environment} /> : null}
        </section>
      </section>
    </main>
  );
}

function PathPicker({ label, path, onSelect }: { label: string; path: string; onSelect: () => void }) {
  return (
    <div className="input-panel">
      <label>{label}</label>
      <div className="path-row">
        <div className={path ? 'path-value' : 'path-placeholder'} title={path || undefined}>
          {path || '선택 대기'}
        </div>
        <button type="button" className="secondary-action" onClick={onSelect}>
          선택
        </button>
      </div>
    </div>
  );
}

function StatusFilters({
  activeFilter,
  summary,
  onChange,
}: {
  activeFilter: DiffStatus | 'all';
  summary: CompareSummary | null;
  onChange: (filter: DiffStatus | 'all') => void;
}) {
  return (
    <div className="filter-bar">
      {filters.map((filter) => (
        <button
          key={filter}
          type="button"
          className={activeFilter === filter ? 'active' : ''}
          onClick={() => onChange(filter)}
        >
          {filter === 'all' ? '전체' : statusLabels[filter]}
          <span>{filterCount(filter, summary)}</span>
        </button>
      ))}
    </div>
  );
}

function ResultList({
  results,
  selectedPath,
  onSelect,
}: {
  results: PathDiff[];
  selectedPath: string | null;
  onSelect: (path: string) => void;
}) {
  if (results.length === 0) {
    return <div className="empty-state">표시할 결과가 없습니다.</div>;
  }

  return (
    <div className="rows">
      {results.map((result) => (
        <button
          type="button"
          key={`${result.status}:${result.relative_path}`}
          className={selectedPath === result.relative_path ? 'result-row selected' : 'result-row'}
          onClick={() => onSelect(result.relative_path)}
        >
          <span className={`status-dot ${result.status}`} />
          <span className="result-path">{result.relative_path}</span>
          <span className={`status-badge ${result.status}`}>{statusLabels[result.status]}</span>
        </button>
      ))}
    </div>
  );
}

function SummaryPanel({ summary }: { summary: CompareSummary | null }) {
  return (
    <section className="section-block">
      <h2>Summary</h2>
      <div className="summary-grid">
        <SummaryItem label="Changed" value={summary?.changed ?? 0} />
        <SummaryItem label="Added" value={summary?.added ?? 0} />
        <SummaryItem label="Deleted" value={summary?.deleted ?? 0} />
        <SummaryItem label="Unchanged" value={summary?.unchanged ?? 0} />
      </div>
    </section>
  );
}

function SummaryItem({ label, value }: { label: string; value: number }) {
  return (
    <div className="summary-item">
      <span>{label}</span>
      <strong>{value.toLocaleString()}</strong>
    </div>
  );
}

function SelectedDiffPanel({ diff }: { diff: PathDiff | null }) {
  return (
    <section className="section-block">
      <h2>Selected</h2>
      {diff ? (
        <div className="metadata">
          <MetadataRow label="Path" value={diff.relative_path} />
          <MetadataRow label="Status" value={statusLabels[diff.status]} />
          <MetadataRow label="Left" value={entryDescription(diff.left)} />
          <MetadataRow label="Right" value={entryDescription(diff.right)} />
        </div>
      ) : (
        <div className="empty-inline">결과 항목을 선택하세요.</div>
      )}
    </section>
  );
}

function MetadataRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="metadata-row">
      <span>{label}</span>
      <code>{value}</code>
    </div>
  );
}

function LogPanel({ logs }: { logs: LogEntry[] }) {
  return (
    <section className="section-block">
      <h2>Logs</h2>
      {logs.length === 0 ? (
        <div className="empty-inline">로그 없음</div>
      ) : (
        <div className="log-list">
          {logs.map((log, index) => (
            <div className={`log-row ${log.level}`} key={`${index}:${log.message}`}>
              {log.message}
            </div>
          ))}
        </div>
      )}
    </section>
  );
}

function EnvironmentPanel({ environment }: { environment: EnvironmentInfo }) {
  return (
    <section className="section-block environment">
      <h2>도구 상태</h2>
      <div className="tool-table">
        {environment.tools.map((tool) => (
          <div className="tool-row" key={tool.id}>
            <div>
              <strong>{tool.display_name}</strong>
              <span>{roleLabels[tool.role]}</span>
            </div>
            <code>{tool.relative_path}</code>
            <span className={tool.available ? 'status ok' : 'status missing'}>
              {tool.available ? '사용 가능' : '없음'}
            </span>
          </div>
        ))}
      </div>
    </section>
  );
}

function filterCount(filter: DiffStatus | 'all', summary: CompareSummary | null) {
  if (!summary) {
    return 0;
  }
  if (filter === 'all') {
    return summary.total_results;
  }
  switch (filter) {
    case 'added':
      return summary.added;
    case 'deleted':
      return summary.deleted;
    case 'changed':
      return summary.changed;
    case 'unchanged':
      return summary.unchanged;
    case 'moved_or_renamed_candidate':
      return summary.moved_or_renamed_candidates;
    case 'error':
      return 0;
  }
}

function entryDescription(entry: FileEntry | null) {
  if (!entry) {
    return '-';
  }
  return `${entry.kind}, ${entry.size.toLocaleString()} bytes`;
}

function toMessage(reason: unknown) {
  return reason instanceof Error ? reason.message : String(reason);
}

function isTauriRuntime() {
  return '__TAURI_INTERNALS__' in window;
}
