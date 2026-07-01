import { useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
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

type CacheBucketStatus = {
  name: string;
  path: string;
  exists: boolean;
  file_count: number;
  total_bytes: number;
};

type CacheStatus = {
  root: string;
  exists: boolean;
  total_bytes: number;
  buckets: CacheBucketStatus[];
};

type HashMode = 'never' | 'changed_candidates' | 'all';
type DiffStatus = 'added' | 'deleted' | 'changed' | 'unchanged' | 'moved_or_renamed_candidate' | 'error';
type EntryKind = 'file' | 'directory' | 'symlink' | 'other';
type Side = 'left' | 'right';
type InputKind = 'apk' | 'folder';
type DecompileMode = 'full' | 'fast_smali';
type DecompileTool = 'apktool' | 'apkeditor';

type CompareInput = {
  kind: InputKind;
  path: string;
  decompiledPath: string;
};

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

type WorkflowProgress = {
  workflow_id: string;
  phase: string;
  message: string;
  current: number | null;
  total: number | null;
};

type RawTextFile = {
  path: string;
  text: string;
  bytes: number;
  truncated: boolean;
};

type DecompileLog = {
  level: 'info' | 'warning' | 'error';
  message: string;
};

type DecompileResult = {
  success: boolean;
  output_dir: string;
  logs: DecompileLog[];
  duration_ms: number;
  failure_hint: string | null;
};

type SmaliDiffStatus = 'added' | 'deleted' | 'changed' | 'unchanged' | 'error';

type LineRange = {
  start: number;
  end: number;
};

type SmaliMethodSummary = {
  added: number;
  deleted: number;
  changed: number;
  unchanged: number;
};

type MethodDiff = {
  signature: string;
  status: SmaliDiffStatus;
  left_range: LineRange | null;
  right_range: LineRange | null;
};

type SmaliFileSummary = {
  path: string;
  class_hash: string;
  header_hash: string;
  field_hash: string;
  method_count: number;
};

type SmaliCompareResult = {
  success: boolean;
  fallback_reason: string | null;
  class_status: SmaliDiffStatus;
  method_summary: SmaliMethodSummary;
  methods: MethodDiff[];
  left: SmaliFileSummary | null;
  right: SmaliFileSummary | null;
};

type LineDiffStatus = 'equal' | 'changed' | 'added' | 'deleted';

type LineDiffSummary = {
  equal: number;
  changed: number;
  added: number;
  deleted: number;
};

type LineDiffRow = {
  status: LineDiffStatus;
  left_line: number | null;
  right_line: number | null;
  left_text: string | null;
  right_text: string | null;
};

type LineDiffResult = {
  rows: LineDiffRow[];
  summary: LineDiffSummary;
};

type SmaliDetailState =
  | { state: 'idle'; message: string }
  | { state: 'unsupported'; message: string }
  | { state: 'loading'; path: string }
  | { state: 'ready'; path: string; result: SmaliCompareResult }
  | { state: 'error'; path: string; message: string };

type LineDiffState =
  | { state: 'idle'; message: string }
  | { state: 'unsupported'; message: string }
  | { state: 'loading'; signature: string }
  | { state: 'ready'; signature: string; result: LineDiffResult }
  | { state: 'error'; signature: string; message: string };

type RawDiffViewerState =
  | { state: 'closed' }
  | { state: 'loading'; diff: PathDiff }
  | {
      state: 'ready';
      diff: PathDiff;
      left: RawTextFile | null;
      right: RawTextFile | null;
      lineDiff: LineDiffResult | null;
      diffMessage: string | null;
    }
  | { state: 'error'; diff: PathDiff; message: string };

type LogEntry = {
  level: 'info' | 'warning' | 'error';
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

const smaliStatusLabels: Record<SmaliDiffStatus, string> = {
  added: '추가',
  deleted: '삭제',
  changed: '변경',
  unchanged: '동일',
  error: '오류',
};

const lineStatusLabels: Record<LineDiffStatus, string> = {
  equal: '동일',
  changed: '변경',
  added: '추가',
  deleted: '삭제',
};

const hashModeLabels: Record<HashMode, string> = {
  changed_candidates: '변경 후보',
  all: '전체 hash',
  never: 'metadata',
};

const inputKindLabels: Record<InputKind, string> = {
  apk: 'APK',
  folder: '폴더',
};

const decompileModeLabels: Record<DecompileMode, string> = {
  full: '전체',
  fast_smali: '빠른 smali',
};

const decompileToolLabels: Record<DecompileTool, string> = {
  apktool: 'apktool',
  apkeditor: 'apkeditor',
};

const filters: Array<DiffStatus | 'all'> = ['all', 'changed', 'added', 'deleted', 'unchanged'];
const sides: Side[] = ['left', 'right'];
const settingsStorageKey = 'apkdiff.gui.settings.v1';

const initialInputs: Record<Side, CompareInput> = {
  left: { kind: 'apk', path: '', decompiledPath: '' },
  right: { kind: 'apk', path: '', decompiledPath: '' },
};

type PersistedSettings = {
  inputs?: Record<Side, CompareInput>;
  outputRoot?: string;
  decompileMode?: DecompileMode;
  decompileTool?: DecompileTool;
  includeResources?: boolean;
  includeAssets?: boolean;
  includeDebugInfo?: boolean;
  forceOutput?: boolean;
  jobs?: string;
  hashMode?: HashMode;
  includeUnchanged?: boolean;
};

export function App() {
  const persistedSettings = useMemo(loadPersistedSettings, []);
  const [environment, setEnvironment] = useState<EnvironmentInfo | null>(null);
  const [cacheStatus, setCacheStatus] = useState<CacheStatus | null>(null);
  const [inputs, setInputs] = useState<Record<Side, CompareInput>>(persistedSettings.inputs ?? initialInputs);
  const [outputRoot, setOutputRoot] = useState(persistedSettings.outputRoot ?? '');
  const [decompileMode, setDecompileMode] = useState<DecompileMode>(persistedSettings.decompileMode ?? 'full');
  const [decompileTool, setDecompileTool] = useState<DecompileTool>(persistedSettings.decompileTool ?? 'apktool');
  const [includeResources, setIncludeResources] = useState(persistedSettings.includeResources ?? true);
  const [includeAssets, setIncludeAssets] = useState(persistedSettings.includeAssets ?? true);
  const [includeDebugInfo, setIncludeDebugInfo] = useState(persistedSettings.includeDebugInfo ?? true);
  const [forceOutput, setForceOutput] = useState(persistedSettings.forceOutput ?? true);
  const [jobs, setJobs] = useState(persistedSettings.jobs ?? '');
  const [hashMode, setHashMode] = useState<HashMode>(persistedSettings.hashMode ?? 'changed_candidates');
  const [includeUnchanged, setIncludeUnchanged] = useState(persistedSettings.includeUnchanged ?? false);
  const [activeFilter, setActiveFilter] = useState<DiffStatus | 'all'>('all');
  const [compareResult, setCompareResult] = useState<CompareResult | null>(null);
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [smaliDetail, setSmaliDetail] = useState<SmaliDetailState>({
    state: 'idle',
    message: 'smali 파일을 선택하면 method-level diff가 표시됩니다.',
  });
  const [lineDiff, setLineDiff] = useState<LineDiffState>({
    state: 'idle',
    message: 'method를 선택하면 해당 범위의 line diff가 표시됩니다.',
  });
  const [workflowStatus, setWorkflowStatus] = useState<WorkflowProgress | null>(null);
  const [rawDiffViewer, setRawDiffViewer] = useState<RawDiffViewerState>({ state: 'closed' });
  const [selectedMethodSignature, setSelectedMethodSignature] = useState<string | null>(null);
  const lineDiffRequestId = useRef(0);
  const workflowRequestId = useRef(0);
  const workflowIdRef = useRef<string | null>(null);
  const [isRunning, setIsRunning] = useState(false);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauriRuntime()) {
      setLogs([{ level: 'info', message: '브라우저 preview 모드입니다. Backend command는 Tauri 앱에서 실행됩니다.' }]);
      return;
    }

    invoke<EnvironmentInfo>('environment_info')
      .then((info) => {
        setEnvironment(info);
        setOutputRoot((current) => current || joinPath(info.workspace_root, '.apkdiff', 'decompiled'));
        refreshCacheStatus();
      })
      .catch((reason: unknown) => {
        setError(toMessage(reason));
      });
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) {
      return;
    }

    let disposed = false;
    let releaseListener: (() => void) | null = null;
    listen<WorkflowProgress>('workflow_progress', (event) => {
      if (event.payload.workflow_id !== workflowIdRef.current) {
        return;
      }
      setWorkflowStatus(event.payload);
    }).then((release) => {
      if (disposed) {
        release();
      } else {
        releaseListener = release;
      }
    });

    return () => {
      disposed = true;
      releaseListener?.();
    };
  }, []);

  useEffect(() => {
    if (rawDiffViewer.state === 'closed') {
      return;
    }

    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setRawDiffViewer({ state: 'closed' });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [rawDiffViewer.state]);

  useEffect(() => {
    savePersistedSettings({
      inputs,
      outputRoot,
      decompileMode,
      decompileTool,
      includeResources,
      includeAssets,
      includeDebugInfo,
      forceOutput,
      jobs,
      hashMode,
      includeUnchanged,
    });
  }, [
    decompileMode,
    decompileTool,
    forceOutput,
    hashMode,
    includeAssets,
    includeDebugInfo,
    includeResources,
    includeUnchanged,
    inputs,
    jobs,
    outputRoot,
  ]);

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

  useEffect(() => {
    if (!selectedDiff) {
      setSmaliDetail({
        state: 'idle',
        message: 'smali 파일을 선택하면 method-level diff가 표시됩니다.',
      });
      resetLineDiff();
      return;
    }

    if (!isSmaliComparable(selectedDiff)) {
      setSmaliDetail({
        state: 'unsupported',
        message: smaliUnsupportedReason(selectedDiff),
      });
      resetLineDiff();
      return;
    }

    if (!isTauriRuntime()) {
      setSmaliDetail({
        state: 'unsupported',
        message: 'smali 상세 diff는 Tauri 앱 실행 환경에서 사용할 수 있습니다.',
      });
      resetLineDiff();
      return;
    }

    let cancelled = false;
    setSmaliDetail({ state: 'loading', path: selectedDiff.relative_path });
    resetLineDiff();

    invoke<SmaliCompareResult>('compare_smali_files', {
      options: {
        left_path: selectedDiff.left.absolute_path,
        right_path: selectedDiff.right.absolute_path,
        include_debug_info: includeDebugInfo,
      },
    })
      .then((result) => {
        if (cancelled) {
          return;
        }
        setSmaliDetail({ state: 'ready', path: selectedDiff.relative_path, result });
        if (!result.success && result.fallback_reason) {
          setLogs((current) => [
            ...current,
            { level: 'warning', message: `smali fallback: ${result.fallback_reason}` },
          ]);
        }
      })
      .catch((reason: unknown) => {
        if (cancelled) {
          return;
        }
        const message = toMessage(reason);
        setSmaliDetail({ state: 'error', path: selectedDiff.relative_path, message });
        setLogs((current) => [...current, { level: 'error', message: `smali diff 실패: ${message}` }]);
      });

    return () => {
      cancelled = true;
    };
  }, [includeDebugInfo, selectedDiff]);

  const needsDecompile = sides.some((side) => inputs[side].kind === 'apk');
  const canRun = sides.every((side) => inputs[side].path.length > 0) && (!needsDecompile || outputRoot.length > 0) && !isRunning;

  function resetLineDiff() {
    lineDiffRequestId.current += 1;
    setSelectedMethodSignature(null);
    setLineDiff({
      state: 'idle',
      message: 'method를 선택하면 해당 범위의 line diff가 표시됩니다.',
    });
  }

  function appendLogs(entries: LogEntry[]) {
    setLogs((current) => [...current, ...entries]);
  }

  async function refreshCacheStatus() {
    if (!isTauriRuntime()) {
      return;
    }
    try {
      setCacheStatus(await invoke<CacheStatus>('cache_status', { root: null }));
    } catch (reason) {
      appendLogs([{ level: 'warning', message: `cache 상태 확인 실패: ${toMessage(reason)}` }]);
    }
  }

  async function cleanupCache() {
    if (!isTauriRuntime()) {
      appendLogs([{ level: 'error', message: 'cache 정리는 Tauri 앱 실행 환경에서 사용할 수 있습니다.' }]);
      return;
    }
    try {
      const status = await invoke<CacheStatus>('cleanup_cache', { root: null });
      setCacheStatus(status);
      appendLogs([{ level: 'info', message: 'cache 정리 완료' }]);
    } catch (reason) {
      appendLogs([{ level: 'error', message: `cache 정리 실패: ${toMessage(reason)}` }]);
    }
  }

  function isWorkflowActive(requestId: number) {
    return workflowRequestId.current === requestId;
  }

  async function cancelWorkflow() {
    if (!isRunning) {
      return;
    }
    const workflowId = workflowIdRef.current;
    workflowRequestId.current += 1;
    setIsRunning(false);
    setWorkflowStatus((current) =>
      current
        ? { ...current, phase: 'cancelled', message: '취소 요청됨: 실행 중인 단계가 정리되면 중단됩니다.' }
        : {
            workflow_id: workflowId ?? '',
            phase: 'cancelled',
            message: '취소 요청됨: 실행 중인 단계가 정리되면 중단됩니다.',
            current: null,
            total: null,
          },
    );
    if (workflowId && isTauriRuntime()) {
      try {
        await invoke('cancel_workflow', { workflowId });
      } catch (reason) {
        appendLogs([{ level: 'warning', message: `취소 요청 전달 실패: ${toMessage(reason)}` }]);
      }
    }
    appendLogs([{ level: 'warning', message: '취소 요청됨: 현재 실행 결과는 화면에 반영하지 않습니다.' }]);
  }

  async function runLineDiff(method: MethodDiff, result: SmaliCompareResult) {
    setSelectedMethodSignature(method.signature);

    if (!result.left || !result.right || !method.left_range || !method.right_range) {
      setLineDiff({
        state: 'unsupported',
        message: '양쪽 line range가 있는 method만 line diff를 열 수 있습니다.',
      });
      return;
    }
    if (!isTauriRuntime()) {
      setLineDiff({
        state: 'unsupported',
        message: 'line diff는 Tauri 앱 실행 환경에서 사용할 수 있습니다.',
      });
      return;
    }

    setLineDiff({ state: 'loading', signature: method.signature });
    const requestId = lineDiffRequestId.current + 1;
    lineDiffRequestId.current = requestId;
    try {
      const diff = await invoke<LineDiffResult>('compare_line_ranges', {
        options: {
          left_path: result.left.path,
          right_path: result.right.path,
          left_range: method.left_range,
          right_range: method.right_range,
        },
      });
      if (lineDiffRequestId.current !== requestId) {
        return;
      }
      setLineDiff({ state: 'ready', signature: method.signature, result: diff });
    } catch (reason) {
      if (lineDiffRequestId.current !== requestId) {
        return;
      }
      const message = toMessage(reason);
      setLineDiff({ state: 'error', signature: method.signature, message });
      appendLogs([{ level: 'error', message: `line diff 실패: ${message}` }]);
    }
  }

  function updateInputKind(side: Side, kind: InputKind) {
    setInputs((current) => ({
      ...current,
      [side]: { kind, path: '', decompiledPath: '' },
    }));
  }

  async function selectInput(side: Side) {
    const input = inputs[side];
    if (!isTauriRuntime()) {
      appendLogs([{ level: 'error', message: '입력 선택은 Tauri 앱 실행 환경에서 사용할 수 있습니다.' }]);
      return;
    }

    try {
      const selected = await open({
        directory: input.kind === 'folder',
        multiple: false,
        title: `${sideLabel(side)} ${inputKindLabels[input.kind]} 선택`,
        filters: input.kind === 'apk' ? [{ name: 'APK', extensions: ['apk'] }] : undefined,
      });
      if (typeof selected !== 'string') {
        return;
      }

      setInputs((current) => ({
        ...current,
        [side]: { ...current[side], path: selected, decompiledPath: '' },
      }));
    } catch (reason) {
      appendLogs([{ level: 'error', message: `입력 선택 실패: ${toMessage(reason)}` }]);
    }
  }

  async function selectOutputRoot() {
    if (!isTauriRuntime()) {
      appendLogs([{ level: 'error', message: '출력 폴더 선택은 Tauri 앱 실행 환경에서 사용할 수 있습니다.' }]);
      return;
    }

    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: '디컴파일 출력 기준 폴더 선택',
      });
      if (typeof selected === 'string') {
        setOutputRoot(selected);
      }
    } catch (reason) {
      appendLogs([{ level: 'error', message: `출력 폴더 선택 실패: ${toMessage(reason)}` }]);
    }
  }

  async function runWorkflow() {
    if (!canRun) {
      return;
    }
    if (!isTauriRuntime()) {
      appendLogs([{ level: 'error', message: '실행은 Tauri 앱 실행 환경에서 사용할 수 있습니다.' }]);
      return;
    }

    const requestId = workflowRequestId.current + 1;
    const workflowId = `workflow-${Date.now()}-${requestId}`;
    workflowRequestId.current = requestId;
    workflowIdRef.current = workflowId;
    setIsRunning(true);
    setError(null);
    setWorkflowStatus({
      workflow_id: workflowId,
      phase: 'prepare',
      message: '비교 준비 중',
      current: null,
      total: null,
    });
    setSelectedPath(null);
    setSmaliDetail({
      state: 'idle',
      message: 'smali 파일을 선택하면 method-level diff가 표시됩니다.',
    });
    resetLineDiff();
    setCompareResult(null);
    setLogs([{ level: 'info', message: '비교 워크플로우 시작' }]);

    try {
      const leftRoot = await resolveCompareRoot('left', requestId);
      if (!isWorkflowActive(requestId)) {
        return;
      }
      const rightRoot = await resolveCompareRoot('right', requestId);
      if (!isWorkflowActive(requestId)) {
        return;
      }

      appendLogs([{ level: 'info', message: `폴더 비교 시작: ${leftRoot} ↔ ${rightRoot}` }]);
      const result = await invoke<CompareResult>('compare_folders_progress', {
        workflowId,
        options: {
          left_root: leftRoot,
          right_root: rightRoot,
          scan: {
            include_hidden: true,
            follow_symlinks: false,
            hash_mode: hashMode,
          },
          include_unchanged: includeUnchanged,
          cache: {
            enabled: true,
            cache_root: null,
          },
        },
      });
      if (!isWorkflowActive(requestId)) {
        return;
      }
      setCompareResult(result);
      setWorkflowStatus({
        workflow_id: workflowId,
        phase: 'done',
        message: `비교 완료: 결과 ${result.summary.total_results}개`,
        current: result.summary.total_results,
        total: result.summary.total_results,
      });
      appendLogs([{ level: 'info', message: `비교 완료: 결과 ${result.summary.total_results}개` }]);
    } catch (reason) {
      if (!isWorkflowActive(requestId)) {
        return;
      }
      const message = toMessage(reason);
      setError(message);
      appendLogs([{ level: 'error', message }]);
    } finally {
      if (isTauriRuntime()) {
        invoke('finish_workflow', { workflowId }).catch(() => undefined);
      }
      if (isWorkflowActive(requestId)) {
        setIsRunning(false);
      }
    }
  }

  async function resolveCompareRoot(side: Side, requestId: number) {
    const input = inputs[side];
    if (input.kind === 'folder') {
      return input.path;
    }

    const outputDir = deriveOutputDir(outputRoot, side, input.path);
    appendLogs([{ level: 'info', message: `${sideLabel(side)} APK 디컴파일 시작: ${outputDir}` }]);

    setWorkflowStatus({
      workflow_id: workflowIdRef.current ?? '',
      phase: 'decompile',
      message: `${sideLabel(side)} APK 디컴파일 중`,
      current: side === 'left' ? 1 : 2,
      total: 3,
    });

    const result = await invoke<DecompileResult>('run_decompile_progress', {
      workflowId: workflowIdRef.current ?? '',
      options: {
        input_apk: input.path,
        output_dir: outputDir,
        mode: decompileMode,
        tool: decompileTool,
        include_resources: decompileMode === 'full' && includeResources,
        include_assets: decompileMode === 'full' && includeAssets,
        include_debug_info: includeDebugInfo,
        jobs: parseJobs(jobs),
        force: forceOutput,
      },
    });
    if (!isWorkflowActive(requestId)) {
      return result.output_dir;
    }

    appendLogs(
      result.logs.map((log) => ({
        level: log.level,
        message: `${sideLabel(side)}: ${log.message}`,
      })),
    );

    if (!result.success) {
      throw new Error(result.failure_hint ? `${sideLabel(side)} 디컴파일 실패: ${result.failure_hint}` : `${sideLabel(side)} 디컴파일 실패`);
    }

    setInputs((current) => ({
      ...current,
      [side]: { ...current[side], decompiledPath: result.output_dir },
    }));
    appendLogs([{ level: 'info', message: `${sideLabel(side)} 디컴파일 완료: ${result.output_dir}` }]);
    return result.output_dir;
  }

  async function openRawDiff(diff: PathDiff) {
    if (!canViewRawDiff(diff)) {
      appendLogs([{ level: 'warning', message: 'raw 보기는 파일 항목에서만 사용할 수 있습니다.' }]);
      return;
    }
    if (!isTauriRuntime()) {
      appendLogs([{ level: 'error', message: 'raw 보기는 Tauri 앱 실행 환경에서 사용할 수 있습니다.' }]);
      return;
    }

    setRawDiffViewer({ state: 'loading', diff });
    try {
      const [left, right] = await Promise.all([
        diff.left?.kind === 'file'
          ? invoke<RawTextFile>('read_text_file', { path: diff.left.absolute_path })
          : Promise.resolve(null),
        diff.right?.kind === 'file'
          ? invoke<RawTextFile>('read_text_file', { path: diff.right.absolute_path })
          : Promise.resolve(null),
      ]);

      let lineDiff: LineDiffResult | null = null;
      let diffMessage: string | null = null;
      if (diff.left?.kind === 'file' && diff.right?.kind === 'file') {
        try {
          lineDiff = await invoke<LineDiffResult>('compare_line_ranges', {
            options: {
              left_path: diff.left.absolute_path,
              right_path: diff.right.absolute_path,
              left_range: null,
              right_range: null,
            },
          });
        } catch (reason) {
          diffMessage = `line diff 계산 생략: ${toMessage(reason)}`;
        }
      }

      setRawDiffViewer({ state: 'ready', diff, left, right, lineDiff, diffMessage });
    } catch (reason) {
      setRawDiffViewer({ state: 'error', diff, message: toMessage(reason) });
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
        {sides.map((side) => (
          <InputPicker
            key={side}
            side={side}
            input={inputs[side]}
            disabled={isRunning}
            onKindChange={(kind) => updateInputKind(side, kind)}
            onSelect={() => selectInput(side)}
          />
        ))}
      </section>

      <section className="options workflow-options" aria-label="디컴파일 옵션">
        <div>
          <span className="option-label">디컴파일 모드</span>
          <div className="segmented">
            {(Object.keys(decompileModeLabels) as DecompileMode[]).map((mode) => (
              <button
                type="button"
                key={mode}
                className={decompileMode === mode ? 'active' : ''}
                disabled={isRunning}
                onClick={() => setDecompileMode(mode)}
              >
                {decompileModeLabels[mode]}
              </button>
            ))}
          </div>
        </div>
        <div>
          <span className="option-label">디컴파일 도구</span>
          <div className="segmented">
            {(Object.keys(decompileToolLabels) as DecompileTool[]).map((tool) => (
              <button
                type="button"
                key={tool}
                className={decompileTool === tool ? 'active' : ''}
                disabled={isRunning || decompileMode === 'fast_smali'}
                onClick={() => setDecompileTool(tool)}
              >
                {decompileToolLabels[tool]}
              </button>
            ))}
          </div>
        </div>
        <label className="checkbox">
          <input
            type="checkbox"
            checked={includeResources}
            disabled={isRunning || decompileMode === 'fast_smali'}
            onChange={(event) => setIncludeResources(event.currentTarget.checked)}
          />
          resource 포함
        </label>
        <label className="checkbox">
          <input
            type="checkbox"
            checked={includeAssets}
            disabled={isRunning || decompileMode === 'fast_smali'}
            onChange={(event) => setIncludeAssets(event.currentTarget.checked)}
          />
          asset 포함
        </label>
        <label className="checkbox">
          <input
            type="checkbox"
            checked={includeDebugInfo}
            disabled={isRunning}
            onChange={(event) => setIncludeDebugInfo(event.currentTarget.checked)}
          />
          debug 포함
        </label>
        <label className="checkbox">
          <input
            type="checkbox"
            checked={forceOutput}
            disabled={isRunning}
            onChange={(event) => setForceOutput(event.currentTarget.checked)}
          />
          출력 덮어쓰기
        </label>
        <label className="compact-field">
          <span className="option-label">Jobs</span>
          <input
            type="number"
            min="1"
            value={jobs}
            disabled={isRunning}
            onChange={(event) => setJobs(event.currentTarget.value)}
            placeholder="auto"
          />
        </label>
      </section>

      <section className="options compare-options" aria-label="비교 옵션">
        <div className="output-picker">
          <span className="option-label">출력 기준 폴더</span>
          <div className="path-row">
            <div className={outputRoot ? 'path-value' : 'path-placeholder'} title={outputRoot || undefined}>
              {outputRoot || '선택 대기'}
            </div>
            <button type="button" className="secondary-action" disabled={isRunning} onClick={selectOutputRoot}>
              선택
            </button>
          </div>
        </div>
        <div>
          <span className="option-label">Hash 정책</span>
          <div className="segmented">
            {(Object.keys(hashModeLabels) as HashMode[]).map((mode) => (
              <button
                type="button"
                key={mode}
                className={hashMode === mode ? 'active' : ''}
                disabled={isRunning}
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
            disabled={isRunning}
            onChange={(event) => setIncludeUnchanged(event.currentTarget.checked)}
          />
          unchanged 포함
        </label>
        <button type="button" className="primary-action" disabled={!canRun} onClick={runWorkflow}>
          {isRunning ? '실행 중' : '비교 실행'}
        </button>
        <button type="button" className="secondary-action" disabled={!isRunning} onClick={cancelWorkflow}>
          취소
        </button>
      </section>

      <WorkflowStatusBar status={workflowStatus} running={isRunning} />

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
            onOpen={openRawDiff}
          />
        </aside>

        <section className="details" aria-label="상세 정보">
          <div className="panel-header">
            <strong>상세</strong>
            <span>{selectedDiff ? statusLabels[selectedDiff.status] : '선택 대기'}</span>
          </div>
          {error ? <p className="error">{error}</p> : null}
          <SummaryPanel summary={compareResult?.summary ?? null} />
          <SelectedDiffPanel diff={selectedDiff} onOpen={openRawDiff} />
          <SmaliDetailPanel
            detail={smaliDetail}
            lineDiff={lineDiff}
            selectedMethodSignature={selectedMethodSignature}
            onMethodSelect={runLineDiff}
          />
          <DiagnosticPanel
            environment={environment}
            outputRoot={outputRoot}
            cacheStatus={cacheStatus}
            onRefreshCache={refreshCacheStatus}
            onCleanupCache={cleanupCache}
          />
        </section>
      </section>
      <LogPanel logs={logs} />
      <RawDiffModal viewer={rawDiffViewer} onClose={() => setRawDiffViewer({ state: 'closed' })} />
    </main>
  );
}

function InputPicker({
  side,
  input,
  disabled,
  onKindChange,
  onSelect,
}: {
  side: Side;
  input: CompareInput;
  disabled: boolean;
  onKindChange: (kind: InputKind) => void;
  onSelect: () => void;
}) {
  return (
    <div className="input-panel">
      <div className="side-header">
        <label>{sideLabel(side)}</label>
        <div className="segmented small">
          {(Object.keys(inputKindLabels) as InputKind[]).map((kind) => (
            <button
              type="button"
              key={kind}
              className={input.kind === kind ? 'active' : ''}
              disabled={disabled}
              onClick={() => onKindChange(kind)}
            >
              {inputKindLabels[kind]}
            </button>
          ))}
        </div>
      </div>
      <div className="path-row">
        <div className={input.path ? 'path-value' : 'path-placeholder'} title={input.path || undefined}>
          {input.path || '선택 대기'}
        </div>
        <button type="button" className="secondary-action" disabled={disabled} onClick={onSelect}>
          선택
        </button>
      </div>
      {input.decompiledPath ? (
        <div className="decompiled-path" title={input.decompiledPath}>
          output: {input.decompiledPath}
        </div>
      ) : null}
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
  onOpen,
}: {
  results: PathDiff[];
  selectedPath: string | null;
  onSelect: (path: string) => void;
  onOpen: (diff: PathDiff) => void;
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
          onDoubleClick={() => onOpen(result)}
        >
          <span className={`status-dot ${result.status}`} />
          <span className="result-path">{result.relative_path}</span>
          <span className={`status-badge ${result.status}`}>{statusLabels[result.status]}</span>
        </button>
      ))}
    </div>
  );
}

function WorkflowStatusBar({ status, running }: { status: WorkflowProgress | null; running: boolean }) {
  const current = status?.current ?? null;
  const total = status?.total ?? null;
  const hasCount = typeof current === 'number' && typeof total === 'number' && total > 0;
  const percent = hasCount ? Math.min(100, Math.round((current / total) * 100)) : null;
  const countText = hasCount
    ? `${current.toLocaleString()} / ${total.toLocaleString()}`
    : running
      ? '긴 작업은 백그라운드에서 실행됩니다.'
      : '비교 실행을 누르면 진행 상태가 표시됩니다.';

  return (
    <section className={`workflow-status ${running ? 'running' : ''} ${status?.phase ?? 'idle'}`}>
      <div className="spinner" aria-hidden="true" />
      <div className="workflow-status-text">
        <strong>{status?.message ?? '대기 중'}</strong>
        <span>{countText}</span>
      </div>
      <div className="workflow-progress" aria-hidden="true">
        <span style={{ width: percent === null ? '35%' : `${percent}%` }} />
      </div>
    </section>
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

function SelectedDiffPanel({ diff, onOpen }: { diff: PathDiff | null; onOpen: (diff: PathDiff) => void }) {
  return (
    <section className="section-block">
      <div className="section-title-row">
        <h2>Selected</h2>
        {diff ? (
          <button type="button" className="secondary-action compact-action" disabled={!canViewRawDiff(diff)} onClick={() => onOpen(diff)}>
            보기
          </button>
        ) : null}
      </div>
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

function SmaliDetailPanel({
  detail,
  lineDiff,
  selectedMethodSignature,
  onMethodSelect,
}: {
  detail: SmaliDetailState;
  lineDiff: LineDiffState;
  selectedMethodSignature: string | null;
  onMethodSelect: (method: MethodDiff, result: SmaliCompareResult) => void;
}) {
  return (
    <section className="section-block">
      <h2>Smali Detail</h2>
      {detail.state === 'idle' || detail.state === 'unsupported' ? (
        <div className="empty-inline">{detail.message}</div>
      ) : null}
      {detail.state === 'loading' ? <div className="empty-inline">method-level diff 계산 중: {detail.path}</div> : null}
      {detail.state === 'error' ? <p className="inline-error">{detail.message}</p> : null}
      {detail.state === 'ready' ? (
        <SmaliResultView
          result={detail.result}
          selectedMethodSignature={selectedMethodSignature}
          onMethodSelect={(method) => onMethodSelect(method, detail.result)}
        />
      ) : null}
      <LineDiffPanel diff={lineDiff} />
    </section>
  );
}

function SmaliResultView({
  result,
  selectedMethodSignature,
  onMethodSelect,
}: {
  result: SmaliCompareResult;
  selectedMethodSignature: string | null;
  onMethodSelect: (method: MethodDiff) => void;
}) {
  const visibleMethods = result.methods.filter((method) => method.status !== 'unchanged');
  const methods = visibleMethods.length > 0 ? visibleMethods : result.methods.slice(0, 30);

  return (
    <div className="smali-detail">
      {!result.success && result.fallback_reason ? (
        <p className="inline-warning">parser fallback: {result.fallback_reason}</p>
      ) : null}
      <div className="summary-grid method-summary">
        <SummaryItem label="Changed" value={result.method_summary.changed} />
        <SummaryItem label="Added" value={result.method_summary.added} />
        <SummaryItem label="Deleted" value={result.method_summary.deleted} />
        <SummaryItem label="Unchanged" value={result.method_summary.unchanged} />
      </div>
      <div className="metadata smali-file-summary">
        <MetadataRow label="Class" value={smaliStatusLabels[result.class_status]} />
        <MetadataRow label="Left methods" value={String(result.left?.method_count ?? 0)} />
        <MetadataRow label="Right methods" value={String(result.right?.method_count ?? 0)} />
      </div>
      {methods.length === 0 ? (
        <div className="empty-inline">method 변경이 없습니다.</div>
      ) : (
        <div className="method-list">
          {methods.map((method) => (
            <button
              type="button"
              className={selectedMethodSignature === method.signature ? 'method-row selected' : 'method-row'}
              key={`${method.status}:${method.signature}`}
              disabled={!method.left_range || !method.right_range}
              onClick={() => onMethodSelect(method)}
            >
              <span className={`status-badge ${method.status}`}>{smaliStatusLabels[method.status]}</span>
              <code>{method.signature}</code>
              <span>{rangeText(method.left_range, method.right_range)}</span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

function LineDiffPanel({ diff }: { diff: LineDiffState }) {
  return (
    <div className="line-diff-block">
      <h3>Line Diff</h3>
      {diff.state === 'idle' || diff.state === 'unsupported' ? <div className="empty-inline">{diff.message}</div> : null}
      {diff.state === 'loading' ? <div className="empty-inline">line diff 계산 중: {diff.signature}</div> : null}
      {diff.state === 'error' ? <p className="inline-error">{diff.message}</p> : null}
      {diff.state === 'ready' ? <LineDiffRows diff={diff.result} /> : null}
    </div>
  );
}

function LineDiffRows({ diff }: { diff: LineDiffResult }) {
  return (
    <div className="line-diff">
      <div className="line-diff-summary">
        <span>변경 {diff.summary.changed}</span>
        <span>추가 {diff.summary.added}</span>
        <span>삭제 {diff.summary.deleted}</span>
        <span>동일 {diff.summary.equal}</span>
      </div>
      <div className="line-diff-table">
        {diff.rows.map((row, index) => (
          <div className={`line-row ${row.status}`} key={`${index}:${row.left_line ?? '-'}:${row.right_line ?? '-'}`}>
            <span className="line-number">{row.left_line ?? ''}</span>
            <code>{row.left_text ?? ''}</code>
            <span className="line-number">{row.right_line ?? ''}</span>
            <code>{row.right_text ?? ''}</code>
            <span className={`status-badge ${row.status}`}>{lineStatusLabels[row.status]}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

function RawDiffModal({ viewer, onClose }: { viewer: RawDiffViewerState; onClose: () => void }) {
  if (viewer.state === 'closed') {
    return null;
  }

  const diff = viewer.diff;
  return (
    <div className="modal-backdrop" role="presentation">
      <section className="raw-diff-modal" role="dialog" aria-modal="true" aria-label="Raw diff 보기">
        <header className="modal-header">
          <div>
            <strong>{diff.relative_path}</strong>
            <span>{statusLabels[diff.status]} · ESC로 닫기</span>
          </div>
          <button type="button" className="secondary-action compact-action" onClick={onClose}>
            닫기
          </button>
        </header>
        <div className="modal-body">
          {viewer.state === 'loading' ? <div className="modal-message">파일 읽는 중</div> : null}
          {viewer.state === 'error' ? <p className="inline-error">{viewer.message}</p> : null}
          {viewer.state === 'ready' ? (
            <>
              {viewer.left?.truncated || viewer.right?.truncated ? (
                <p className="inline-warning">큰 파일이라 처음 {formatBytes(10 * 1024 * 1024)}까지만 표시합니다.</p>
              ) : null}
              {viewer.diffMessage ? <p className="inline-warning">{viewer.diffMessage}</p> : null}
              <RawDiffTable
                left={viewer.left}
                right={viewer.right}
                rows={rawDiffRows(viewer)}
              />
            </>
          ) : null}
        </div>
      </section>
    </div>
  );
}

function RawDiffTable({
  left,
  right,
  rows,
}: {
  left: RawTextFile | null;
  right: RawTextFile | null;
  rows: LineDiffRow[];
}) {
  return (
    <section className="raw-diff-view">
      <div className="raw-diff-header">
        <div>
          <strong>Left</strong>
          <span>{left ? `${formatBytes(left.bytes)} · ${left.path}` : '파일 없음'}</span>
        </div>
        <div>
          <strong>Right</strong>
          <span>{right ? `${formatBytes(right.bytes)} · ${right.path}` : '파일 없음'}</span>
        </div>
      </div>
      <div className="raw-diff-table">
        {rows.length === 0 ? (
          <div className="empty-state">표시할 line이 없습니다.</div>
        ) : (
          rows.map((row, index) => (
            <div className={`raw-diff-row ${row.status}`} key={`${index}:${row.left_line ?? '-'}:${row.right_line ?? '-'}`}>
              <span className="line-number">{row.left_line ?? ''}</span>
              <code>{row.left_text ?? ''}</code>
              <span className="line-number">{row.right_line ?? ''}</span>
              <code>{row.right_text ?? ''}</code>
            </div>
          ))
        )}
      </div>
    </section>
  );
}

function LogPanel({ logs }: { logs: LogEntry[] }) {
  const logEndRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    logEndRef.current?.scrollIntoView({ block: 'end' });
  }, [logs]);

  return (
    <section className="terminal-log" aria-label="실행 로그">
      <header>
        <strong>Logs</strong>
        <span>{logs.length.toLocaleString()} lines</span>
      </header>
      <div className="terminal-output" role="log" aria-live="polite">
        {logs.length === 0 ? <div className="terminal-line muted">로그 없음</div> : null}
        {logs.map((log, index) => (
          <div className={`terminal-line ${log.level}`} key={`${index}:${log.message}`}>
            <span>{log.level}</span>
            <code>{log.message}</code>
          </div>
        ))}
        <div ref={logEndRef} />
      </div>
    </section>
  );
}

function DiagnosticPanel({
  environment,
  outputRoot,
  cacheStatus,
  onRefreshCache,
  onCleanupCache,
}: {
  environment: EnvironmentInfo | null;
  outputRoot: string;
  cacheStatus: CacheStatus | null;
  onRefreshCache: () => void;
  onCleanupCache: () => void;
}) {
  const cacheRoot = cacheStatus?.root ?? (environment ? joinPath(environment.workspace_root, '.apkdiff', 'cache') : '-');
  return (
    <section className="section-block environment">
      <h2>진단</h2>
      <div className="metadata diagnostic-paths">
        <MetadataRow label="Workspace" value={environment?.workspace_root ?? '-'} />
        <MetadataRow label="Cache root" value={cacheRoot} />
        <MetadataRow label="Output root" value={outputRoot || '-'} />
      </div>
      <div className="diagnostic-actions">
        <button type="button" className="secondary-action" onClick={onRefreshCache}>
          cache 새로고침
        </button>
        <button type="button" className="secondary-action" onClick={onCleanupCache}>
          cache 정리
        </button>
      </div>
      {cacheStatus ? <CacheStatusPanel status={cacheStatus} /> : <div className="empty-inline">cache 상태 대기 중</div>}
      <h3>도구 상태</h3>
      {environment ? (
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
      ) : (
        <div className="empty-inline">Tauri 앱 실행 환경에서 tool 상태를 확인할 수 있습니다.</div>
      )}
    </section>
  );
}

function CacheStatusPanel({ status }: { status: CacheStatus }) {
  return (
    <div className="cache-status">
      <div className="cache-total">
        <span>{status.exists ? '사용 가능' : '미생성'}</span>
        <strong>{formatBytes(status.total_bytes)}</strong>
      </div>
      <div className="cache-buckets">
        {status.buckets.map((bucket) => (
          <div className="cache-bucket" key={bucket.name}>
            <strong>{bucket.name}</strong>
            <span>{bucket.file_count.toLocaleString()} files</span>
            <code>{formatBytes(bucket.total_bytes)}</code>
          </div>
        ))}
      </div>
    </div>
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

function isSmaliComparable(diff: PathDiff): diff is PathDiff & { left: FileEntry; right: FileEntry } {
  return (
    diff.left !== null &&
    diff.right !== null &&
    diff.left.kind === 'file' &&
    diff.right.kind === 'file' &&
    diff.relative_path.toLowerCase().endsWith('.smali') &&
    (diff.status === 'changed' || diff.status === 'unchanged')
  );
}

function smaliUnsupportedReason(diff: PathDiff) {
  if (!diff.relative_path.toLowerCase().endsWith('.smali')) {
    return 'smali 파일이 아니므로 method-level diff 대상이 아닙니다.';
  }
  if (!diff.left || !diff.right) {
    return '추가/삭제 파일은 양쪽 파일이 모두 없어 method-level diff를 계산하지 않습니다.';
  }
  if (diff.left.kind !== 'file' || diff.right.kind !== 'file') {
    return '파일 항목만 method-level diff를 계산할 수 있습니다.';
  }
  return '이 항목은 method-level diff 대상이 아닙니다.';
}

function rangeText(left: LineRange | null, right: LineRange | null) {
  const leftText = left ? `${left.start}-${left.end}` : '-';
  const rightText = right ? `${right.start}-${right.end}` : '-';
  return `L ${leftText} / R ${rightText}`;
}

function canViewRawDiff(diff: PathDiff) {
  return diff.left?.kind === 'file' || diff.right?.kind === 'file';
}

function rawDiffRows(viewer: Extract<RawDiffViewerState, { state: 'ready' }>): LineDiffRow[] {
  if (viewer.lineDiff) {
    return viewer.lineDiff.rows;
  }

  const leftLines = viewer.left ? splitRawLines(viewer.left.text) : [];
  const rightLines = viewer.right ? splitRawLines(viewer.right.text) : [];
  const count = Math.max(leftLines.length, rightLines.length);
  return Array.from({ length: count }, (_, index) => {
    const leftText = leftLines[index] ?? null;
    const rightText = rightLines[index] ?? null;
    const status: LineDiffStatus =
      leftText === null ? 'added' : rightText === null ? 'deleted' : leftText === rightText ? 'equal' : 'changed';
    return {
      status,
      left_line: leftText === null ? null : index + 1,
      right_line: rightText === null ? null : index + 1,
      left_text: leftText,
      right_text: rightText,
    };
  });
}

function splitRawLines(text: string) {
  return text.length === 0 ? [] : text.split(/\r?\n/);
}

function formatBytes(value: number) {
  if (value < 1024) {
    return `${value} B`;
  }
  if (value < 1024 * 1024) {
    return `${(value / 1024).toFixed(1)} KB`;
  }
  return `${(value / (1024 * 1024)).toFixed(1)} MB`;
}

function sideLabel(side: Side) {
  return side === 'left' ? 'Left' : 'Right';
}

function parseJobs(value: string) {
  if (!value.trim()) {
    return null;
  }
  const parsed = Number(value);
  return Number.isInteger(parsed) && parsed > 0 ? parsed : null;
}

function deriveOutputDir(outputRoot: string, side: Side, inputPath: string) {
  return joinPath(outputRoot, side, sanitizeName(baseName(inputPath)));
}

function baseName(path: string) {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts.at(-1) ?? 'input';
}

function sanitizeName(name: string) {
  return name.replace(/\.apk$/i, '').replace(/[^a-zA-Z0-9._-]+/g, '_') || 'apk';
}

function joinPath(...parts: string[]) {
  const separator = parts[0]?.includes('\\') ? '\\' : '/';
  return parts
    .map((part, index) => {
      if (index === 0) {
        return part.replace(/[\\/]+$/g, '');
      }
      return part.replace(/^[\\/]+|[\\/]+$/g, '');
    })
    .filter(Boolean)
    .join(separator);
}

function loadPersistedSettings(): PersistedSettings {
  if (!isBrowserRuntime()) {
    return {};
  }
  try {
    const raw = window.localStorage.getItem(settingsStorageKey);
    return raw ? normalizePersistedSettings(JSON.parse(raw) as PersistedSettings) : {};
  } catch {
    return {};
  }
}

function normalizePersistedSettings(settings: PersistedSettings): PersistedSettings {
  return {
    inputs: normalizeInputs(settings.inputs),
    outputRoot: typeof settings.outputRoot === 'string' ? settings.outputRoot : undefined,
    decompileMode: isDecompileMode(settings.decompileMode) ? settings.decompileMode : undefined,
    decompileTool: isDecompileTool(settings.decompileTool) ? settings.decompileTool : undefined,
    includeResources: typeof settings.includeResources === 'boolean' ? settings.includeResources : undefined,
    includeAssets: typeof settings.includeAssets === 'boolean' ? settings.includeAssets : undefined,
    includeDebugInfo: typeof settings.includeDebugInfo === 'boolean' ? settings.includeDebugInfo : undefined,
    forceOutput: typeof settings.forceOutput === 'boolean' ? settings.forceOutput : undefined,
    jobs: typeof settings.jobs === 'string' ? settings.jobs : undefined,
    hashMode: isHashMode(settings.hashMode) ? settings.hashMode : undefined,
    includeUnchanged: typeof settings.includeUnchanged === 'boolean' ? settings.includeUnchanged : undefined,
  };
}

function normalizeInputs(inputs: PersistedSettings['inputs']) {
  if (!inputs) {
    return undefined;
  }
  const left = normalizeInput(inputs.left);
  const right = normalizeInput(inputs.right);
  return left && right ? { left, right } : undefined;
}

function normalizeInput(input: CompareInput | undefined) {
  if (!input || !isInputKind(input.kind) || typeof input.path !== 'string') {
    return undefined;
  }
  return {
    kind: input.kind,
    path: input.path,
    decompiledPath: typeof input.decompiledPath === 'string' ? input.decompiledPath : '',
  };
}

function isInputKind(value: unknown): value is InputKind {
  return value === 'apk' || value === 'folder';
}

function isDecompileMode(value: unknown): value is DecompileMode {
  return value === 'full' || value === 'fast_smali';
}

function isDecompileTool(value: unknown): value is DecompileTool {
  return value === 'apktool' || value === 'apkeditor';
}

function isHashMode(value: unknown): value is HashMode {
  return value === 'never' || value === 'changed_candidates' || value === 'all';
}

function savePersistedSettings(settings: PersistedSettings) {
  if (!isBrowserRuntime()) {
    return;
  }
  try {
    window.localStorage.setItem(settingsStorageKey, JSON.stringify(settings));
  } catch {
    // 저장 실패는 비교 workflow를 막지 않는다.
  }
}

function toMessage(reason: unknown) {
  return reason instanceof Error ? reason.message : String(reason);
}

function isBrowserRuntime() {
  return typeof window !== 'undefined';
}

function isTauriRuntime() {
  if (!isBrowserRuntime()) {
    return false;
  }
  const tauriWindow = window as Window & {
    __TAURI__?: unknown;
    __TAURI_INTERNALS__?: unknown;
  };
  return Boolean(tauriWindow.__TAURI__ || tauriWindow.__TAURI_INTERNALS__);
}
