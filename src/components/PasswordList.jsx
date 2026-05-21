import { useState, useEffect } from 'preact/hooks'
import { getPasswords, deletePassword, decryptPassword } from '../api/tauri.js'

export default function PasswordList({ refreshTrigger, onDelete }) {
  const [passwords, setPasswords] = useState([])
  const [loading, setLoading] = useState(true)
  const [visiblePasswords, setVisiblePasswords] = useState({})
  const [copiedId, setCopiedId] = useState(null)

  useEffect(() => {
    loadPasswords()
  }, [refreshTrigger])

  const loadPasswords = async () => {
    setLoading(true)
    const result = await getPasswords()
    if (result.success) {
      setPasswords(result.data || [])
    }
    setLoading(false)
  }

  const togglePasswordVisibility = async (entry) => {
    const id = entry.id
    if (visiblePasswords[id]) {
      setVisiblePasswords((prev) => {
        const next = { ...prev }
        delete next[id]
        return next
      })
    } else {
      const result = await decryptPassword(
        {
          ciphertext: entry.encrypted_password,
          nonce: entry.nonce,
          salt: entry.salt,
        }
      )
      if (result.success) {
        setVisiblePasswords((prev) => ({
          ...prev,
          [id]: result.data,
        }))
      }
    }
  }

  const copyToClipboard = async (text, id) => {
    await navigator.clipboard.writeText(text)
    setCopiedId(id)
    setTimeout(() => setCopiedId(null), 2000)
  }

  const handleDelete = async (id) => {
    if (confirm('确定要删除这个密码吗？')) {
      const result = await deletePassword(id)
      if (result.success) {
        onDelete()
      }
    }
  }

  if (loading) {
    return <div class="loading">加载中...</div>
  }

  if (passwords.length === 0) {
    return (
      <div class="empty-state">
        <div class="empty-icon">📭</div>
        <h3>还没有保存的密码</h3>
        <p>点击"添加密码"按钮开始保存您的密码</p>
      </div>
    )
  }

  return (
    <div class="password-list">
      {passwords.map((entry) => (
        <div key={entry.id} class="password-card">
          <div class="password-card-header">
            <div class="website-info">
              <span class="website-icon">{getWebsiteIcon(entry.website)}</span>
              <span class="website-name">{entry.website}</span>
            </div>
            <div class="card-actions">
              <button
                class="btn-icon"
                onClick={() => togglePasswordVisibility(entry)}
                title={visiblePasswords[entry.id] ? '隐藏密码' : '显示密码'}
              >
                {visiblePasswords[entry.id] ? '🙈' : '👁️'}
              </button>
              <button
                class="btn-icon"
                onClick={() => handleDelete(entry.id)}
                title="删除"
              >
                🗑️
              </button>
            </div>
          </div>

          <div class="password-card-body">
            <div class="info-row">
              <span class="info-label">用户名</span>
              <div class="info-value">
                <span>{entry.username}</span>
                <button
                  class="btn-copy"
                  onClick={() => copyToClipboard(entry.username, `user-${entry.id}`)}
                >
                  {copiedId === `user-${entry.id}` ? '✓ 已复制' : '复制'}
                </button>
              </div>
            </div>

            <div class="info-row">
              <span class="info-label">密码</span>
              <div class="info-value">
                <span class="password-text">
                  {visiblePasswords[entry.id] || '••••••••'}
                </span>
                {visiblePasswords[entry.id] && (
                  <button
                    class="btn-copy"
                    onClick={() => copyToClipboard(visiblePasswords[entry.id], `pass-${entry.id}`)}
                  >
                    {copiedId === `pass-${entry.id}` ? '✓ 已复制' : '复制'}
                  </button>
                )}
              </div>
            </div>
          </div>

          <div class="password-card-footer">
            <span class="created-at">创建于 {formatDate(entry.created_at)}</span>
          </div>
        </div>
      ))}
    </div>
  )
}

function getWebsiteIcon(website) {
  const domain = website.toLowerCase()
  if (domain.includes('google')) return '🔍'
  if (domain.includes('github')) return '🐙'
  if (domain.includes('facebook') || domain.includes('meta')) return '👤'
  if (domain.includes('twitter')) return '🐦'
  if (domain.includes('amazon')) return '📦'
  if (domain.includes('apple')) return '🍎'
  if (domain.includes('microsoft')) return '🪟'
  return '🌐'
}

function formatDate(dateStr) {
  const date = new Date(dateStr)
  return date.toLocaleDateString('zh-CN', {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  })
}
