import { useState, useEffect, useCallback } from 'preact/hooks'
import PasswordList from './components/PasswordList.jsx'
import AddPasswordModal from './components/AddPasswordModal.jsx'
import MasterPasswordSetup from './components/MasterPasswordSetup.jsx'
import HealthDashboard from './components/HealthDashboard.jsx'
import {
  initDatabase,
  unlockWithPassword,
  onLockStateChanged,
  lockApp,
  getLockState,
} from './api/tauri.js'

export default function App() {
  const [isDbReady, setIsDbReady] = useState(false)
  const [lockState, setLockState] = useState('needs_setup')
  const [showModal, setShowModal] = useState(false)
  const [showHealthDashboard, setShowHealthDashboard] = useState(false)
  const [refreshTrigger, setRefreshTrigger] = useState(0)

  useEffect(() => {
    const init = async () => {
      const result = await initDatabase()
      if (result.success) {
        setIsDbReady(true)
        const stateResult = await getLockState()
        if (stateResult.success) {
          setLockState(stateResult.data)
        }
      }
    }
    init()
  }, [])

  useEffect(() => {
    const setupListener = async () => {
      const unlisten = await onLockStateChanged((newState) => {
        setLockState(newState)
        if (newState === 'locked') {
          setShowModal(false)
          setShowHealthDashboard(false)
        }
      })
      return () => {
        if (unlisten) unlisten()
      }
    }
    setupListener()
  }, [])

  const handleUnlock = async (password) => {
    const result = await unlockWithPassword(password)
    return result
  }

  const handleLock = useCallback(async () => {
    await lockApp()
  }, [])

  const handleSetupComplete = () => {
    setLockState('unlocked')
  }

  const handlePasswordAdded = () => {
    setRefreshTrigger((prev) => prev + 1)
    setShowModal(false)
  }

  if (!isDbReady) {
    return (
      <div class="app">
        <div class="loading">正在初始化...</div>
      </div>
    )
  }

  if (lockState === 'needs_setup') {
    return (
      <div class="app">
        <MasterPasswordSetup onComplete={handleSetupComplete} />
      </div>
    )
  }

  if (lockState === 'locked') {
    return (
      <div class="app">
        <div class="login-container">
          <h1>🔐 密码管理器</h1>
          <p class="subtitle">应用已锁定，请输入主密码以解锁</p>
          <LoginForm onLogin={handleUnlock} />
        </div>
      </div>
    )
  }

  return (
    <div class="app">
      <header class="app-header">
        <h1>🔐 我的密码</h1>
        <div class="header-actions">
          <button class="btn-secondary" onClick={() => setShowHealthDashboard(true)}>
            📊 健康检查
          </button>
          <button class="btn-secondary" onClick={handleLock}>
            🔒 锁定
          </button>
          <button class="btn-primary" onClick={() => setShowModal(true)}>
            + 添加密码
          </button>
        </div>
      </header>

      <main class="app-main">
        <PasswordList
          refreshTrigger={refreshTrigger}
          onDelete={() => setRefreshTrigger((prev) => prev + 1)}
        />
      </main>

      {showModal && (
        <AddPasswordModal
          onClose={() => setShowModal(false)}
          onAdded={handlePasswordAdded}
        />
      )}

      {showHealthDashboard && (
        <HealthDashboard onClose={() => setShowHealthDashboard(false)} />
      )}
    </div>
  )
}

function LoginForm({ onLogin }) {
  const [password, setPassword] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)

  const handleSubmit = async (e) => {
    e.preventDefault()
    setLoading(true)
    setError('')

    const result = await onLogin(password)
    setLoading(false)

    if (result.success && result.data) {
      setPassword('')
    } else {
      setError('主密码错误，请重试')
    }
  }

  return (
    <form onSubmit={handleSubmit} class="login-form">
      <input
        type="password"
        placeholder="输入主密码"
        value={password}
        onInput={(e) => setPassword(e.target.value)}
        class="form-input"
        required
        autoFocus
      />
      {error && <p class="error-message">{error}</p>}
      <button type="submit" class="btn-primary btn-full" disabled={loading}>
        {loading ? '验证中...' : '解锁'}
      </button>
    </form>
  )
}
