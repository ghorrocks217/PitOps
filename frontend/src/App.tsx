
import { useMemo, useState } from 'react'
import './App.css'

type IconName =
  | 'grid'
  | 'users'
  | 'calendar'
  | 'clipboard'
  | 'settings'
  | 'search'
  | 'bell'
  | 'plus'
  | 'arrow-up-right'
  | 'clock'
  | 'map-pin'
  | 'check'
  | 'chevron-right'
  | 'wrench'
  | 'megaphone'
  | 'menu'
  | 'x'

function Icon({ name, size = 20 }: { name: IconName; size?: number }) {
  const paths: Record<IconName, React.ReactNode> = {
    grid: <><rect x="3" y="3" width="7" height="7" rx="1.5" /><rect x="14" y="3" width="7" height="7" rx="1.5" /><rect x="14" y="14" width="7" height="7" rx="1.5" /><rect x="3" y="14" width="7" height="7" rx="1.5" /></>,
    users: <><path d="M16 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" /><circle cx="10" cy="7" r="4" /><path d="M20 21v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75" /></>,
    calendar: <><rect x="3" y="5" width="18" height="16" rx="2" /><path d="M16 3v4M8 3v4M3 11h18" /></>,
    clipboard: <><rect x="5" y="4" width="14" height="17" rx="2" /><path d="M9 4.5V3h6v1.5M9 10h6M9 14h6M9 18h3" /></>,
    settings: <><circle cx="12" cy="12" r="3" /><path d="m19.4 15 .1.1 1.4 1.1-1.4 2.4-1.7-.6a8 8 0 0 1-1.5.9l-.3 1.8h-2.8l-.3-1.8a8 8 0 0 1-1.5-.9l-1.7.6-1.4-2.4 1.4-1.1a7 7 0 0 1 0-1.8l-1.4-1.1 1.4-2.4 1.7.6a8 8 0 0 1 1.5-.9l.3-1.8h2.8l.3 1.8a8 8 0 0 1 1.5.9l1.7-.6 1.4 2.4-1.4 1.1a7 7 0 0 1 0 1.8Z" transform="translate(-1 -1)" /></>,
    search: <><circle cx="11" cy="11" r="7" /><path d="m20 20-4-4" /></>,
    bell: <><path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9M10 21h4" /></>,
    plus: <><path d="M12 5v14M5 12h14" /></>,
    'arrow-up-right': <><path d="M7 17 17 7M7 7h10v10" /></>,
    clock: <><circle cx="12" cy="12" r="9" /><path d="M12 7v5l3 2" /></>,
    'map-pin': <><path d="M20 10c0 5-8 11-8 11S4 15 4 10a8 8 0 1 1 16 0Z" /><circle cx="12" cy="10" r="2.5" /></>,
    check: <path d="m5 12 4 4L19 6" />,
    'chevron-right': <path d="m9 18 6-6-6-6" />,
    wrench: <><path d="M14.7 6.3a5 5 0 0 0-6.4 6.4L3 18l3 3 5.3-5.3a5 5 0 0 0 6.4-6.4L14 12l-2-2 2.7-3.7Z" /></>,
    megaphone: <><path d="m3 11 18-5v12L3 13v-2Z" /><path d="M11 15.2 13 21H8l-1.8-7.5M21 10v4" /></>,
    menu: <><path d="M4 6h16M4 12h16M4 18h16" /></>,
    x: <><path d="m18 6-12 12M6 6l12 12" /></>,
  }

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.7"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {paths[name]}
    </svg>
  )
}

type Event = {
  id: number
  title: string
  type: string
  date: string
  time: string
  location: string
}

type Task = {
  id: number
  title: string
  project: string
  due: string
  completed: boolean
}

const initialEvents: Event[] = [
  {
    id: 1,
    title: 'Regional Competition',
    type: 'Competition',
    date: 'MAR 14',
    time: '8:00 AM',
    location: 'Albany, NY',
  },
  {
    id: 2,
    title: 'Full Team Meeting',
    type: 'Meeting',
    date: 'MAR 18',
    time: '6:30 PM',
    location: 'Engineering Lab',
  },
  {
    id: 3,
    title: 'Robot Inspection',
    type: 'Workshop',
    date: 'MAR 21',
    time: '4:00 PM',
    location: 'Workshop A',
  },
]

const initialTasks: Task[] = [
  {
    id: 1,
    title: 'Finish drivetrain assembly',
    project: 'Mechanical',
    due: 'Today',
    completed: false,
  },
  {
    id: 2,
    title: 'Test autonomous routines',
    project: 'Programming',
    due: 'Tomorrow',
    completed: false,
  },
  {
    id: 3,
    title: 'Update engineering notebook',
    project: 'Documentation',
    due: 'Mar 12',
    completed: true,
  },
  {
    id: 4,
    title: 'Prepare pit checklist',
    project: 'Operations',
    due: 'Mar 13',
    completed: false,
  },
]

const navigation = [
  { label: 'Overview', icon: 'grid' as const },
  { label: 'Team', icon: 'users' as const },
  { label: 'Events', icon: 'calendar' as const },
  { label: 'Tasks', icon: 'clipboard' as const },
]

function App() {
  const [activePage, setActivePage] = useState('Overview')
  const [tasks, setTasks] = useState(initialTasks)
  const [events, setEvents] = useState(initialEvents)
  const [search, setSearch] = useState('')
  const [showNotifications, setShowNotifications] = useState(false)
  const [showEventForm, setShowEventForm] = useState(false)
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false)
  const [newEventTitle, setNewEventTitle] = useState('')

  const completedTasks = tasks.filter((task) => task.completed).length
  const taskProgress = Math.round((completedTasks / tasks.length) * 100)

  const filteredTasks = useMemo(
    () =>
      tasks.filter((task) =>
        `${task.title} ${task.project}`.toLowerCase().includes(search.toLowerCase()),
      ),
    [tasks, search],
  )

  function toggleTask(id: number) {
    setTasks((current) =>
      current.map((task) =>
        task.id === id ? { ...task, completed: !task.completed } : task,
      ),
    )
  }

  function addEvent(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault()

    if (!newEventTitle.trim()) return

    setEvents((current) => [
      ...current,
      {
        id: Date.now(),
        title: newEventTitle.trim(),
        type: 'New event',
        date: 'TBD',
        time: 'TBD',
        location: 'Location TBD',
      },
    ])

    setNewEventTitle('')
    setShowEventForm(false)
  }

  return (
    <div className="app-shell">
      {mobileMenuOpen && (
        <button
          className="mobile-backdrop"
          aria-label="Close navigation"
          onClick={() => setMobileMenuOpen(false)}
        />
      )}

      <aside className={`sidebar ${mobileMenuOpen ? 'sidebar-open' : ''}`}>
        <div className="brand">
          <div className="brand-mark">
            <Icon name="wrench" size={23} />
          </div>
          <div className="brand-copy">
            <span className="brand-name">PitOps</span>
            <span className="brand-caption">TEAM OPERATIONS</span>
          </div>
          <button
            className="mobile-close icon-button"
            aria-label="Close navigation"
            onClick={() => setMobileMenuOpen(false)}
          >
            <Icon name="x" />
          </button>
        </div>

        <div className="team-switcher">
          <div className="team-avatar">P</div>
          <div className="team-info">
            <strong>My Robotics Team</strong>
            <span>Team workspace</span>
          </div>
          <Icon name="chevron-right" size={16} />
        </div>

        <div className="nav-label">WORKSPACE</div>
        <nav className="main-nav" aria-label="Main navigation">
          {navigation.map((item) => (
            <button
              key={item.label}
              className={`nav-item ${activePage === item.label ? 'active' : ''}`}
              onClick={() => {
                setActivePage(item.label)
                setMobileMenuOpen(false)
              }}
            >
              <Icon name={item.icon} />
              <span>{item.label}</span>
              {item.label === 'Tasks' && (
                <span className="nav-count">{tasks.filter((task) => !task.completed).length}</span>
              )}
            </button>
          ))}
        </nav>

        <div className="nav-label tools-label">MANAGEMENT</div>
        <nav className="main-nav">
          <button
            className={`nav-item ${activePage === 'Settings' ? 'active' : ''}`}
            onClick={() => setActivePage('Settings')}
          >
            <Icon name="settings" />
            <span>Settings</span>
          </button>
        </nav>

        <div className="sidebar-bottom">
          <div className="help-card">
            <div className="help-icon"><Icon name="megaphone" size={18} /></div>
            <strong>Need a hand?</strong>
            <p>Keep your team organized and competition-ready.</p>
            <button onClick={() => setActivePage('Help')}>
              Explore resources <Icon name="arrow-up-right" size={14} />
            </button>
          </div>

          <div className="profile">
            <div className="profile-avatar">GH</div>
            <div className="profile-info">
              <strong>Team Admin</strong>
              <span>Administrator</span>
            </div>
            <button
              className="icon-button profile-settings"
              aria-label="Open settings"
              onClick={() => setActivePage('Settings')}
            >
              <Icon name="settings" size={18} />
            </button>
          </div>
        </div>
      </aside>

      <main className="main-content">
        <header className="topbar">
          <div className="topbar-left">
            <button
              className="mobile-menu icon-button"
              aria-label="Open navigation"
              onClick={() => setMobileMenuOpen(true)}
            >
              <Icon name="menu" />
            </button>
            <div className="breadcrumb">
              <span>Workspace</span>
              <Icon name="chevron-right" size={14} />
              <strong>{activePage}</strong>
            </div>
          </div>

          <div className="topbar-actions">
            <label className="search-box">
              <Icon name="search" size={18} />
              <input
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                placeholder="Search tasks..."
                aria-label="Search tasks"
              />
              <kbd>/</kbd>
            </label>

            <div className="notification-wrap">
              <button
                className="icon-button notification-button"
                aria-label="Notifications"
                onClick={() => setShowNotifications((value) => !value)}
              >
                <Icon name="bell" />
                <span className="notification-dot" />
              </button>

              {showNotifications && (
                <div className="notification-popover">
                  <strong>Notifications</strong>
                  <p>Your workspace is all caught up.</p>
                  <span>No new notifications</span>
                </div>
              )}
            </div>

            <div className="topbar-divider" />
            <div className="topbar-user">
              <div className="profile-avatar small">GH</div>
              <span>Admin</span>
            </div>
          </div>
        </header>

        <div className="page-container">
          <section className="welcome-section">
            <div>
              <div className="eyebrow"><span className="status-pulse" /> TEAM WORKSPACE</div>
              <h1>{activePage === 'Overview' ? 'Good to see you.' : activePage}</h1>
              <p className="welcome-subtitle">
                {activePage === 'Overview'
                  ? "Here's what's happening with your team."
                  : `Your ${activePage.toLowerCase()} workspace at a glance.`}
              </p>
            </div>
            <button className="primary-button" onClick={() => setShowEventForm(true)}>
              <Icon name="plus" size={18} />
              New event
            </button>
          </section>

          {activePage !== 'Overview' && (
            <div className="section-notice">
              <Icon name="grid" size={18} />
              <span>
                This is the first dashboard prototype. The {activePage.toLowerCase()} section
                will get its own full page in a later development stage.
              </span>
            </div>
          )}

          <section className="stats-grid" aria-label="Team statistics">
            <article className="stat-card">
              <div className="stat-top">
                <span className="stat-label">TEAM MEMBERS</span>
                <div className="stat-icon purple"><Icon name="users" /></div>
              </div>
              <div className="stat-value">42</div>
              <div className="stat-foot"><span className="stat-positive">+4</span> from last season</div>
            </article>

            <article className="stat-card">
              <div className="stat-top">
                <span className="stat-label">UPCOMING EVENTS</span>
                <div className="stat-icon blue"><Icon name="calendar" /></div>
              </div>
              <div className="stat-value">{events.length}</div>
              <div className="stat-foot">Scheduled team events</div>
            </article>

            <article className="stat-card">
              <div className="stat-top">
                <span className="stat-label">OPEN TASKS</span>
                <div className="stat-icon orange"><Icon name="clipboard" /></div>
              </div>
              <div className="stat-value">{tasks.length - completedTasks}</div>
              <div className="stat-foot">Across all subteams</div>
            </article>

            <article className="stat-card">
              <div className="stat-top">
                <span className="stat-label">TASK COMPLETION</span>
                <div className="stat-icon green"><Icon name="check" /></div>
              </div>
              <div className="stat-value">{taskProgress}<span className="stat-percent">%</span></div>
              <div className="progress-track"><div style={{ width: `${taskProgress}%` }} /></div>
            </article>
          </section>

          <section className="dashboard-grid">
            <div className="panel events-panel">
              <div className="panel-header">
                <div>
                  <span className="panel-kicker">ON THE CALENDAR</span>
                  <h2>Upcoming events</h2>
                </div>
                <button className="text-button" onClick={() => setActivePage('Events')}>
                  View all <Icon name="arrow-up-right" size={15} />
                </button>
              </div>

              <div className="event-list">
                {events.slice(0, 4).map((event) => (
                  <article className="event-row" key={event.id}>
                    <div className="event-date">
                      <span>{event.date.split(' ')[0]}</span>
                      <strong>{event.date.split(' ')[1] || '—'}</strong>
                    </div>
                    <div className="event-details">
                      <strong>{event.title}</strong>
                      <span><Icon name="clock" size={14} /> {event.time}</span>
                      <span><Icon name="map-pin" size={14} /> {event.location}</span>
                    </div>
                    <span className={`event-type ${event.type === 'Competition' ? 'competition' : ''}`}>
                      {event.type}
                    </span>
                  </article>
                ))}
                {events.length === 0 && <p className="empty-state">No events scheduled yet.</p>}
              </div>
            </div>

            <div className="panel tasks-panel">
              <div className="panel-header">
                <div>
                  <span className="panel-kicker">STAY ON TRACK</span>
                  <h2>Team tasks</h2>
                </div>
                <button className="text-button" onClick={() => setActivePage('Tasks')}>
                  View all <Icon name="arrow-up-right" size={15} />
                </button>
              </div>

              <div className="task-summary">
                <span>{completedTasks} of {tasks.length} completed</span>
                <strong>{taskProgress}%</strong>
              </div>
              <div className="task-progress"><div style={{ width: `${taskProgress}%` }} /></div>

              <div className="task-list">
                {filteredTasks.map((task) => (
                  <label className={`task-row ${task.completed ? 'task-completed' : ''}`} key={task.id}>
                    <input
                      type="checkbox"
                      checked={task.completed}
                      onChange={() => toggleTask(task.id)}
                    />
                    <span className="custom-checkbox"><Icon name="check" size={13} /></span>
                    <span className="task-content">
                      <strong>{task.title}</strong>
                      <span>{task.project}</span>
                    </span>
                    <span className="task-due">{task.due}</span>
                  </label>
                ))}
                {filteredTasks.length === 0 && (
                  <p className="empty-state">No matching tasks found.</p>
                )}
              </div>
            </div>
          </section>

          <section className="bottom-grid">
            <div className="panel announcement-panel">
              <div className="panel-header">
                <div>
                  <span className="panel-kicker">FROM THE TEAM</span>
                  <h2>Announcements</h2>
                </div>
                <div className="announcement-icon"><Icon name="megaphone" /></div>
              </div>
              <div className="announcement-content">
                <span className="announcement-tag">TEAM UPDATE</span>
                <h3>Welcome to your PitOps workspace</h3>
                <p>
                  Keep your team aligned, stay on top of deadlines, and get ready
                  for competition season. Your operations hub starts here.
                </p>
                <span className="announcement-meta">Posted by Team Admin · Just now</span>
              </div>
            </div>

            <div className="panel readiness-panel">
              <div className="panel-header">
                <div>
                  <span className="panel-kicker">SEASON OVERVIEW</span>
                  <h2>Team readiness</h2>
                </div>
                <div className="readiness-icon"><Icon name="wrench" /></div>
              </div>
              <div className="readiness-score">
                <div>
                  <strong>{taskProgress}%</strong>
                  <span>Task completion</span>
                </div>
                <div className="readiness-ring" style={{ '--progress': `${taskProgress}%` } as React.CSSProperties}>
                  <div><Icon name="check" size={22} /></div>
                </div>
              </div>
              <p className="readiness-note">
                {completedTasks} tasks completed. Keep moving forward.
              </p>
            </div>
          </section>

          <footer className="footer">
            <span>© 2026 PitOps</span>
            <span>Built for teams that build robots.</span>
            <span className="footer-status"><span /> All systems operational</span>
          </footer>
        </div>
      </main>

      {showEventForm && (
        <div className="modal-backdrop" onClick={() => setShowEventForm(false)}>
          <form
            className="event-modal"
            onSubmit={addEvent}
            onClick={(event) => event.stopPropagation()}
          >
            <div className="modal-header">
              <div>
                <span className="panel-kicker">CALENDAR</span>
                <h2>Create an event</h2>
              </div>
              <button
                type="button"
                className="icon-button"
                aria-label="Close modal"
                onClick={() => setShowEventForm(false)}
              >
                <Icon name="x" />
              </button>
            </div>
            <label className="form-label" htmlFor="event-title">Event name</label>
            <input
              id="event-title"
              className="form-input"
              value={newEventTitle}
              onChange={(event) => setNewEventTitle(event.target.value)}
              placeholder="e.g. Build season kickoff"
              autoFocus
              required
            />
            <p className="form-hint">Date, time, and location can be added when event management is implemented.</p>
            <div className="modal-actions">
              <button type="button" className="secondary-button" onClick={() => setShowEventForm(false)}>
                Cancel
              </button>
              <button type="submit" className="primary-button">
                <Icon name="plus" size={17} /> Create event
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  )
}

export default App
