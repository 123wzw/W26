import { useState } from 'preact/hooks'
import { addPassword } from '../api/tauri.js'

export default function AddPasswordModal({ onClose, onAdded }) {
  const [website, setWebsite] = useState('')
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const [showPassword, setShowPassword] = useState(false)
  const [error, setError] = useState('')
  const [loading, setLoading] = useState(false)

  const handleSubmit = async (e) => {
    e.preventDefault()
    setLoading(true)
    setError('')

    const result = await addPassword(website, username, password)
    setLoading(false)

    if (result.success) {
      onAdded()
    } else {
      setError(result.error || '添加失败，请重试')
    }
  }

  const generatePassword = () => {
    const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*'
    let newPassword = ''
    for (let i = 0; i < 16; i++) {
      newPassword += chars.charAt(Math.floor(Math.random() * chars.length))
    }
    setPassword(newPassword)
  }

  return (
    <div class="modal-overlay" onClick={onClose}>
      <div class="modal" onClick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>添加新密码</h2>
          <button class="btn-close" onClick={onClose}>
            ×
          </button>
        </div>

        <form onSubmit={handleSubmit} class="modal-body">
          <div class="form-group">
            <label>网站 / 服务名称</label>
            <input
              type="text"
              placeholder="例如: GitHub, Google"
              value={website}
              onInput={(e) => setWebsite(e.target.value)}
              class="form-input"
              required
            />
          </div>

          <div class="form-group">
            <label>用户名 / 邮箱</label>
            <input
              type="text"
              placeholder="your@email.com"
              value={username}
              onInput={(e) => setUsername(e.target.value)}
              class="form-input"
              required
            />
          </div>

          <div class="form-group">
            <label>密码</label>
            <div class="password-input-wrapper">
              <input
                type={showPassword ? 'text' : 'password'}
                placeholder="输入密码"
                value={password}
                onInput={(e) => setPassword(e.target.value)}
                class="form-input"
                required
              />
              <button
                type="button"
                class="btn-toggle-password"
                onClick={() => setShowPassword(!showPassword)}
              >
                {showPassword ? '🙈' : '👁️'}
              </button>
            </div>
            <button
              type="button"
              class="btn-generate"
              onClick={generatePassword}
            >
              🔄 生成强密码
            </button>
          </div>

          {error && <p class="error-message">{error}</p>}

          <div class="modal-actions">
            <button type="button" class="btn-secondary" onClick={onClose}>
              取消
            </button>
            <button type="submit" class="btn-primary" disabled={loading}>
              {loading ? '保存中...' : '保存'}
            </button>
          </div>
        </form>
      </div>
    </div>
  )
}
