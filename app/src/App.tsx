import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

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

const roleLabels: Record<ToolRole, string> = {
  default_full_decompiler: '기본 전체 디컴파일',
  optional_full_decompiler: '대체 전체 디컴파일',
  fast_smali_decompiler: '빠른 smali-only',
  repackaging: '리패키징',
};

export function App() {
  const [environment, setEnvironment] = useState<EnvironmentInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<EnvironmentInfo>('environment_info')
      .then(setEnvironment)
      .catch((reason: unknown) => {
        setError(reason instanceof Error ? reason.message : String(reason));
      });
  }, []);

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
        <div className="input-panel">
          <label>Left APK 또는 폴더</label>
          <div className="path-placeholder">선택 대기</div>
        </div>
        <div className="input-panel">
          <label>Right APK 또는 폴더</label>
          <div className="path-placeholder">선택 대기</div>
        </div>
      </section>

      <section className="options" aria-label="디컴파일 옵션">
        <div>
          <span className="option-label">디컴파일 도구</span>
          <div className="segmented">
            <button type="button" className="active">apktool</button>
            <button type="button">apkeditor</button>
          </div>
        </div>
        <div>
          <span className="option-label">비교 모드</span>
          <div className="segmented">
            <button type="button" className="active">전체</button>
            <button type="button">빠른 smali</button>
          </div>
        </div>
        <label className="checkbox">
          <input type="checkbox" defaultChecked />
          resource 포함
        </label>
      </section>

      <section className="content-grid">
        <aside className="result-list" aria-label="비교 결과">
          <div className="panel-header">
            <strong>결과</strong>
            <span>대기 중</span>
          </div>
          <div className="empty-state">아직 비교가 실행되지 않았습니다.</div>
        </aside>

        <section className="details" aria-label="상세 정보">
          <div className="panel-header">
            <strong>환경</strong>
            <span>{environment ? '감지 완료' : '확인 중'}</span>
          </div>
          {error ? <p className="error">{error}</p> : null}
          {environment ? <EnvironmentPanel environment={environment} /> : null}
        </section>
      </section>
    </main>
  );
}

function EnvironmentPanel({ environment }: { environment: EnvironmentInfo }) {
  return (
    <div className="environment">
      <dl>
        <div>
          <dt>Workspace</dt>
          <dd>{environment.workspace_root}</dd>
        </div>
        <div>
          <dt>Tool directory</dt>
          <dd>{environment.tool_dir}</dd>
        </div>
      </dl>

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

      <h2>디컴파일 모드</h2>
      <div className="mode-list">
        {environment.decompile_modes.map((mode) => (
          <div className="mode-item" key={mode.id}>
            <strong>{mode.display_name}</strong>
            <span>{mode.description}</span>
          </div>
        ))}
      </div>
    </div>
  );
}

