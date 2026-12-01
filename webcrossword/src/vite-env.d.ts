/// <reference types="vite/client" />

// アプリで使う Vite 環境変数の型
interface ImportMetaEnv {
  /** バックエンドAPIのベースURL（本番は /api。未設定ならローカルの http://localhost:12000） */
  readonly VITE_API_BASE_URL?: string
}

interface ImportMeta {
  readonly env: ImportMetaEnv
}
