import { useState } from 'preact/hooks'
import { setMasterPassword } from '../api/tauri.js'

export default function MasterPasswordSetup({ onComplete }) {
  const [password, setPassword] = useState('')
  const [confirmPassword, setConfirmPassword] = useState('')
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)

  const handleSubmit = async (e) => {
    e.preventDefault()
    setError('')

    if (password.length < 8) {
      setError('主密码至少需要8个字符')
      return
    }

    if (password !== confirmPassword) {
      setError('两次输入的密码不一致')
      return
    }

    setLoading(true)
    const result = await setMasterPassword(password)
    setLoading(false)

    if (result.success) {
      onComplete()
    } else {
      setError(result.error || '设置失败，请重试')
    }
  }

  return (
    <div class="setup-container">
      <div class="setup-icon">🔐</div>
      <h1>欢迎使用密码管理器</h1>
      <p class="setup-desc">
        请设置一个主密码来保护您的数据。<br />
        <strong>重要提示：</strong>如果忘记主密码，所有数据将无法恢复！
      </p>

      <form onSubmit={handleSubmit} class="setup-form">
        <div class="form-group">
          <label>设置主密码</label>
          <input
            type="password"
            placeholder="至少8个字符"
            value={password}
            onInput={(e) => setPassword(e.target.value)}
            class="form-input"
            required
          />
        </div>

        <div class="form-group">
          <label>确认主密码</label>
          <input
            type="password"
            placeholder="再次输入主密码"
            value={confirmPassword}
            onInput={(e) => setConfirmPassword(e.target.value)}
            class="form-input"
            required
          />
        </div>

        {error && <p class="error-message">{error}</p>}

        <div class="password-hint">
          <p>💡 建议：</p>
          <ul>
            <li>使用至少12个字符</li>
            <li>包含大小写字母、数字和特殊符号</li>
            <li>不要使用常见词汇或个人信息</li>
          </ul>
        </div>

        <button type="submit" class="btn-primary btn-full" disabled={loading}>
          {loading ? '设置中...' : '设置主密码'}
        </button>
      </form>
    </div>
  )
}
