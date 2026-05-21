import { useState, useEffect } from 'preact/hooks'
import { checkPasswordHealth } from '../api/tauri.js'

export default function HealthDashboard({ onClose }) {
  const [loading, setLoading] = useState(true)
  const [healthData, setHealthData] = useState(null)
  const [error, setError] = useState('')
  const [activeTab, setActiveTab] = useState('overview')

  useEffect(() => {
    loadHealthData()
  }, [])

  const loadHealthData = async () => {
    setLoading(true)
    setError('')
    const result = await checkPasswordHealth()
    setLoading(false)

    if (result.success) {
      setHealthData(result.data)
    } else {
      setError(result.error || '加载健康度数据失败')
    }
  }

  if (loading) {
    return (
      <div class="modal-overlay" onClick={onClose}>
        <div class="modal modal-large" onClick={(e) => e.stopPropagation()}>
          <div class="modal-header">
            <h2>🔍 密码健康度检查</h2>
            <button class="btn-close" onClick={onClose}>×</button>
          </div>
          <div class="modal-body">
            <div class="loading">正在分析密码...</div>
          </div>
        </div>
      </div>
    )
  }

  if (error) {
    return (
      <div class="modal-overlay" onClick={onClose}>
        <div class="modal modal-large" onClick={(e) => e.stopPropagation()}>
          <div class="modal-header">
            <h2>🔍 密码健康度检查</h2>
            <button class="btn-close" onClick={onClose}>×</button>
          </div>
          <div class="modal-body">
            <div class="error-message">{error}</div>
            <button class="btn-primary" onClick={loadHealthData}>重试</button>
          </div>
        </div>
      </div>
    )
  }

  if (!healthData) return null

  const gradeColor = getGradeColor(healthData.overall_grade)

  return (
    <div class="modal-overlay" onClick={onClose}>
      <div class="modal modal-large" onClick={(e) => e.stopPropagation()}>
        <div class="modal-header">
          <h2>🔍 密码健康度检查</h2>
          <button class="btn-close" onClick={onClose}>×</button>
        </div>

        <div class="health-tabs">
          <button
            class={`health-tab ${activeTab === 'overview' ? 'active' : ''}`}
            onClick={() => setActiveTab('overview')}
          >
            📊 总览
          </button>
          <button
            class={`health-tab ${activeTab === 'issues' ? 'active' : ''}`}
            onClick={() => setActiveTab('issues')}
          >
            ⚠️ 问题列表
          </button>
          <button
            class={`health-tab ${activeTab === 'details' ? 'active' : ''}`}
            onClick={() => setActiveTab('details')}
          >
            📋 详细分析
          </button>
        </div>

        <div class="modal-body health-body">
          {activeTab === 'overview' && (
            <OverviewTab data={healthData} gradeColor={gradeColor} />
          )}
          {activeTab === 'issues' && (
            <IssuesTab data={healthData} />
          )}
          {activeTab === 'details' && (
            <DetailsTab data={healthData} />
          )}
        </div>
      </div>
    </div>
  )
}

function OverviewTab({ data, gradeColor }) {
  const distribution = [
    { key: 'very_weak', label: '非常弱', color: '#e74c3c', count: data.strength_distribution.very_weak || 0 },
    { key: 'weak', label: '弱', color: '#e67e22', count: data.strength_distribution.weak || 0 },
    { key: 'medium', label: '中等', color: '#f39c12', count: data.strength_distribution.medium || 0 },
    { key: 'strong', label: '强', color: '#2ecc71', count: data.strength_distribution.strong || 0 },
    { key: 'very_strong', label: '非常强', color: '#27ae60', count: data.strength_distribution.very_strong || 0 },
  ]

  return (
    <div class="overview-tab">
      <div class="grade-section">
        <div class="grade-circle" style={{ borderColor: gradeColor }}>
          <span class="grade-label" style={{ color: gradeColor }}>{data.overall_grade}</span>
        </div>
        <div class="grade-info">
          <h3>总体评分</h3>
          <p>平均分数: {data.average_score.toFixed(1)} / 5.0</p>
          <p>密码总数: {data.total_passwords}</p>
        </div>
      </div>

      <div class="stats-grid">
        <div class="stat-card weak">
          <div class="stat-icon">⚠️</div>
          <div class="stat-value">{data.weak_passwords.length}</div>
          <div class="stat-label">弱密码</div>
        </div>
        <div class="stat-card duplicate">
          <div class="stat-icon">🔄</div>
          <div class="stat-value">{data.duplicated_passwords.length}</div>
          <div class="stat-label">重复密码组</div>
        </div>
        <div class="stat-card strong">
          <div class="stat-icon">✅</div>
          <div class="stat-value">
            {(data.strength_distribution.strong || 0) + (data.strength_distribution.very_strong || 0)}
          </div>
          <div class="stat-label">强密码</div>
        </div>
      </div>

      <div class="distribution-section">
        <h4>密码强度分布</h4>
        <div class="distribution-bars">
          {distribution.map((item) => (
            <div key={item.key} class="distribution-item">
              <div class="distribution-label">
                <span class="distribution-dot" style={{ background: item.color }}></span>
                {item.label}
              </div>
              <div class="distribution-bar-wrapper">
                <div
                  class="distribution-bar"
                  style={{
                    width: `${data.total_passwords ? (item.count / data.total_passwords) * 100 : 0}%`,
                    background: item.color,
                  }}
                ></div>
              </div>
              <div class="distribution-count">{item.count}</div>
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}

function IssuesTab({ data }) {
  const weakEntries = data.analyses.filter(
    (a) => a.strength === 'very_weak' || a.strength === 'weak' || a.is_common
  )
  const duplicateEntries = data.analyses.filter((a) => a.is_duplicate)

  return (
    <div class="issues-tab">
      {weakEntries.length === 0 && duplicateEntries.length === 0 ? (
        <div class="empty-state">
          <div class="empty-icon">🎉</div>
          <h3>太棒了！</h3>
          <p>您的所有密码都很健康</p>
        </div>
      ) : (
        <>
          {weakEntries.length > 0 && (
            <div class="issue-section">
              <h4>⚠️ 弱密码 ({weakEntries.length})</h4>
              <div class="issue-list">
                {weakEntries.map((entry) => (
                  <div key={entry.id} class="issue-item">
                    <div class="issue-header">
                      <span class="issue-website">{entry.website}</span>
                      <span class="issue-score" style={{ background: getScoreColor(entry.score) }}>
                        {entry.score}/5
                      </span>
                    </div>
                    <div class="issue-username">{entry.username}</div>
                    <div class="issue-problems">
                      {entry.issues.map((issue, i) => (
                        <span key={i} class="problem-tag">{issue}</span>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}

          {duplicateEntries.length > 0 && (
            <div class="issue-section">
              <h4>🔄 重复密码 ({duplicateEntries.length})</h4>
              <div class="issue-list">
                {data.duplicated_passwords.map((group, groupIndex) => (
                  <div key={groupIndex} class="duplicate-group">
                    <div class="duplicate-group-header">
                      第 {groupIndex + 1} 组 - {group.length} 个密码重复
                    </div>
                    <div class="duplicate-items">
                      {group.map((id) => {
                        const entry = data.analyses.find((a) => a.id === id)
                        return entry ? (
                          <div key={id} class="duplicate-item">
                            <span class="issue-website">{entry.website}</span>
                            <span class="issue-username">{entry.username}</span>
                          </div>
                        ) : null
                      })}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          )}
        </>
      )}
    </div>
  )
}

function DetailsTab({ data }) {
  return (
    <div class="details-tab">
      <div class="details-table-wrapper">
        <table class="details-table">
          <thead>
            <tr>
              <th>网站</th>
              <th>用户名</th>
              <th>长度</th>
              <th>大写</th>
              <th>小写</th>
              <th>数字</th>
              <th>符号</th>
              <th>分数</th>
              <th>状态</th>
            </tr>
          </thead>
          <tbody>
            {data.analyses.map((entry) => (
              <tr key={entry.id}>
                <td>{entry.website}</td>
                <td>{entry.username}</td>
                <td>{entry.length}</td>
                <td>{entry.has_uppercase ? '✓' : '✗'}</td>
                <td>{entry.has_lowercase ? '✓' : '✗'}</td>
                <td>{entry.has_digits ? '✓' : '✗'}</td>
                <td>{entry.has_special ? '✓' : '✗'}</td>
                <td>
                  <span class="score-badge" style={{ background: getScoreColor(entry.score) }}>
                    {entry.score}/5
                  </span>
                </td>
                <td>
                  {entry.is_duplicate && <span class="status-tag duplicate">重复</span>}
                  {entry.is_common && <span class="status-tag common">常见</span>}
                  {!entry.is_duplicate && !entry.is_common && (
                    <span class="status-tag ok">正常</span>
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}

function getGradeColor(grade) {
  switch (grade) {
    case 'A+':
    case 'A':
      return '#27ae60'
    case 'B+':
    case 'B':
      return '#2ecc71'
    case 'C+':
    case 'C':
      return '#f39c12'
    case 'D':
      return '#e67e22'
    default:
      return '#e74c3c'
  }
}

function getScoreColor(score) {
  if (score >= 4) return '#27ae60'
  if (score >= 3) return '#f39c12'
  return '#e74c3c'
}
