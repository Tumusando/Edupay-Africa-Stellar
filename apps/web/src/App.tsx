import { FormEvent, useEffect, useMemo, useState } from 'react'
import { QRCodeSVG } from 'qrcode.react'

type Role = 'student' | 'parent' | 'sponsor'
type User = { email: string; name: string; role?: Role; demo?: boolean }
type Payment = {
  payerName: string
  studentNumber: string
  beneficiaryName: string
  school: string
  amount: string
  receiver: string
  memo: string
}
type Transaction = { hash: string; amount: string; date: string; status: string; reference: string }

const API_URL = (import.meta.env.VITE_API_BASE_URL || '').replace(/\/$/, '')
const EXPLORER = 'https://stellar.expert/explorer/testnet/tx/'
const initialPayment: Payment = { payerName: '', studentNumber: '', beneficiaryName: '', school: '', amount: '', receiver: '', memo: 'School fees payment' }

function readStorage<T>(key: string, fallback: T): T {
  try { return JSON.parse(localStorage.getItem(key) || '') as T } catch { return fallback }
}
function newReference() { return `EP-${Date.now().toString(36).toUpperCase()}-${Math.random().toString(36).slice(2, 7).toUpperCase()}` }

function App() {
  const [user, setUser] = useState<User | null>(() => readStorage<User | null>('edupay-user', null))
  const [authMode, setAuthMode] = useState<'login' | 'register' | 'forgot'>('login')
  const [authError, setAuthError] = useState('')
  const [authBusy, setAuthBusy] = useState(false)
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [name, setName] = useState('')
  const [page, setPage] = useState<'home' | 'pay' | 'activity' | 'wallet'>('home')
  const [paymentStarted, setPaymentStarted] = useState(false)
  const [role, setRole] = useState<Role>('parent')
  const [payment, setPayment] = useState<Payment>(() => readStorage('edupay-payment', initialPayment))
  const [reference, setReference] = useState(newReference)
  const [wallet, setWallet] = useState(() => localStorage.getItem('edupay-school-wallet') || '')
  const [transactions, setTransactions] = useState<Transaction[]>(() => readStorage('edupay-transactions', []))
  const [notice, setNotice] = useState('')
  const [submitted, setSubmitted] = useState(false)
  const [busy, setBusy] = useState(false)

  useEffect(() => { localStorage.setItem('edupay-payment', JSON.stringify(payment)) }, [payment])
  useEffect(() => { localStorage.setItem('edupay-transactions', JSON.stringify(transactions)) }, [transactions])

  const paymentLink = useMemo(() => {
    const params = new URLSearchParams({ ref: reference, studentNumber: payment.studentNumber, amount: payment.amount || '0', receiver: payment.receiver || wallet || 'school-wallet' })
    return `${window.location.origin}/pay?${params.toString()}`
  }, [payment, reference, wallet])

  const update = (field: keyof Payment, value: string) => {
    setPayment((current) => ({ ...current, [field]: value }))
    setSubmitted(false)
    setNotice('')
  }

  async function authenticate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    setAuthError('')
    if (authMode === 'forgot') {
      setAuthError('If this email exists, reset instructions will be sent. The email service will be connected in the next backend phase.')
      return
    }
    setAuthBusy(true)
    try {
      const endpoint = authMode === 'register' ? '/api/v1/auth/register' : '/api/v1/auth/login'
      const response = await fetch(`${API_URL}${endpoint}`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ email, password }) })
      if (!response.ok) {
        if (response.status === 404 || response.status === 405) throw new TypeError('Authentication API is not configured')
        throw new Error((await response.json()).error || 'Could not complete authentication')
      }
      let body = await response.json()
      if (authMode === 'register') {
        const loginResponse = await fetch(`${API_URL}/api/v1/auth/login`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ email, password }) })
        if (loginResponse.ok) body = await loginResponse.json()
      }
      if (body.data?.token) localStorage.setItem('edupay-token', body.data.token)
      const account = { email: email.trim().toLowerCase(), name: name || email.split('@')[0] }
      localStorage.setItem('edupay-user', JSON.stringify(account))
      setUser(account)
    } catch (error) {
      const networkError = error instanceof TypeError || (error instanceof Error && /fetch|network|failed/i.test(error.message))
      if (networkError) {
        const account = { email: email.trim().toLowerCase(), name: name || email.split('@')[0], demo: true }
        localStorage.setItem('edupay-user', JSON.stringify(account))
        setUser(account)
      } else setAuthError(error instanceof Error ? error.message : 'Authentication failed.')
    } finally { setAuthBusy(false) }
  }

  function useDemoMode() {
    const account = { email: 'demo@edupay.africa', name: 'Demo account', demo: true }
    localStorage.setItem('edupay-user', JSON.stringify(account))
    setUser(account)
  }
  function signOut() { localStorage.removeItem('edupay-user'); localStorage.removeItem('edupay-token'); setUser(null) }
  function startPayment(selectedRole?: Role) { if (selectedRole) setRole(selectedRole); setPaymentStarted(Boolean(selectedRole)); setPage('pay'); setNotice('') }

  async function submitPayment(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const receiver = payment.receiver || wallet
    setBusy(true); setNotice('')
    try {
      if (!receiver || receiver.length !== 56 || !receiver.startsWith('G')) throw new Error('Add a valid 56-character Stellar school wallet address first.')
      const response = await fetch(`${API_URL}/api/stellar/pay`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ toPublicKey: receiver, amount: payment.amount, memo: `${reference} ${payment.studentNumber} ${payment.memo}` }) })
      const body = await response.json()
      if (!response.ok || !body.success) throw new Error(body.message || 'The Testnet payment was not submitted.')
      const hash = body.data?.hash || body.data?.transactionId || body.transactionId
      if (!hash) throw new Error('The API did not return a blockchain transaction hash.')
      setTransactions((items) => [{ hash, amount: payment.amount, date: new Date().toISOString(), status: 'Confirmed on Testnet', reference }, ...items])
      setSubmitted(true); setNotice('Payment submitted successfully. The hash can be verified on Stellar Testnet.'); setPage('activity')
    } catch (error) {
      const message = error instanceof TypeError
        ? 'Backend ntiyafunguka kuri localhost:5000. Tangiza backend ushyiremo PAYER_SECRET, hanyuma usubire ukande Submit.'
        : error instanceof Error ? error.message : 'Payment failed. Check the API and Testnet wallet setup.'
      setNotice(message)
    } finally { setBusy(false) }
  }

  if (!user) return <div className="auth-shell"><div className="auth-brand"><span className="brand-mark">E</span><span>EduPay <em>Africa</em></span></div><div className="auth-card"><div className="auth-copy"><p className="eyebrow">STELLAR EDUCATION PAYMENTS</p><h1>Welcome to EduPay Africa.</h1><p>Secure, transparent fee payments for families, schools, and sponsors across Africa.</p><div className="auth-points"><span>✓ Testnet verified</span><span>✓ Shareable payment QR</span><span>✓ Clear payment history</span></div></div><form onSubmit={authenticate} className="auth-form"><div className="auth-tabs"><button type="button" className={authMode === 'login' ? 'active' : ''} onClick={() => setAuthMode('login')}>Sign in</button><button type="button" className={authMode === 'register' ? 'active' : ''} onClick={() => setAuthMode('register')}>Create account</button><button type="button" className="ghost" onClick={() => setAuthMode('forgot')}>Forgot password?</button></div><h2>{authMode === 'forgot' ? 'Reset your password' : authMode === 'login' ? 'Welcome back' : 'Create your account'}</h2><p className="muted">{authMode === 'forgot' ? 'Enter your email to recover access.' : authMode === 'login' ? 'Sign in to manage your school payments.' : 'Create one account. Choose Student, Parent or Sponsor when you pay.'}</p>{authMode === 'register' && <label>Full name<input required value={name} onChange={(e) => setName(e.target.value)} placeholder="Your name" /></label>}<label>Email address<input required type="email" value={email} onChange={(e) => setEmail(e.target.value)} placeholder="you@example.com" /></label>{authMode !== 'forgot' && <label>Password<input required minLength={authMode === 'register' ? 6 : 1} type="password" value={password} onChange={(e) => setPassword(e.target.value)} placeholder={authMode === 'register' ? 'At least 6 characters' : 'Your password'} /></label>}{authError && <div className="error">{authError}</div>}<button disabled={authBusy} type="submit">{authBusy ? 'Please wait…' : authMode === 'forgot' ? 'Send reset instructions' : authMode === 'login' ? 'Sign in' : 'Create account'}</button>{authMode !== 'forgot' && <button type="button" className="demo-button" onClick={useDemoMode}>Continue in demo mode</button>}</form></div><footer>EduPay Africa · Built for transparent education finance.</footer></div>

  const roleCards: { role: Role; title: string; icon: string; text: string }[] = [
    { role: 'student', title: 'Student', icon: '🎓', text: 'Pay your own fees using your student number.' },
    { role: 'parent', title: 'Parent / Guardian', icon: '👨‍👩‍👧', text: 'Pay school fees for your child or dependent.' },
    { role: 'sponsor', title: 'Sponsor / Donor', icon: '💛', text: 'Support a student with a transparent payment.' },
  ]

  return <div className="app-shell"><header className="topbar"><div className="brand"><span className="brand-mark">E</span><span>EduPay <em>Africa</em></span></div><nav>{(['home', 'pay', 'activity', 'wallet'] as const).map((item) => <button key={item} className={page === item ? 'nav-active' : ''} onClick={() => item === 'pay' ? startPayment() : setPage(item)}>{item === 'home' ? 'Overview' : item === 'pay' ? 'New payment' : item === 'activity' ? 'Activity' : 'School wallet'}</button>)}</nav><div className="account"><span>{user.name}</span><button onClick={signOut}>Sign out</button></div></header><main className="dashboard">
    {page === 'home' && <><div className="welcome"><div><p className="eyebrow">WELCOME TO EDUPAY AFRICA</p><h1>Hello, {user.name.split(' ')[0]}.</h1><p>Choose how you are paying when you are ready to create a payment.</p></div><button onClick={() => startPayment()}>+ New payment</button></div><div className="stats"><div><small>Payments recorded</small><strong>{transactions.length}</strong><span>On this device</span></div><div><small>Latest status</small><strong>{transactions[0]?.status || 'Ready'}</strong><span>Stellar Testnet</span></div><div><small>Wallet status</small><strong>{wallet ? 'Connected' : 'Not set'}</strong><span>{wallet ? `${wallet.slice(0, 6)}…${wallet.slice(-4)}` : 'Add school wallet'}</span></div></div><section className="card role-preview"><p className="eyebrow">PAYMENT STARTING POINT</p><h2>Who are you paying as?</h2><p>Choose one option to open the right payment form.</p><div className="role-cards">{roleCards.map((card) => <button key={card.role} className="role-card" onClick={() => startPayment(card.role)}><span className="role-icon">{card.icon}</span><span className="status ready">READY</span><h3>{card.title}</h3><p>{card.text}</p><strong>Continue →</strong></button>)}</div></section></>}
    {page === 'pay' && !paymentStarted && <div className="page-heading"><p className="eyebrow">NEW PAYMENT</p><h1>Choose your payment type.</h1><p>Start by telling us who is paying. We will show only the fields that matter.</p><div className="role-cards role-cards-large">{roleCards.map((card) => <button key={card.role} className="role-card" onClick={() => startPayment(card.role)}><span className="role-icon">{card.icon}</span><span className="status ready">READY</span><h2>{card.title}</h2><p>{card.text}</p><strong>Continue as {card.title} →</strong></button>)}</div></div>}
    {page === 'pay' && paymentStarted && <div className="page-heading"><p className="eyebrow">{role.toUpperCase()} PAYMENT</p><h1>Complete the payment details.</h1><p>Enter the beneficiary information, then share the QR or submit the Testnet payment.</p><div className="payment-layout"><section className="card"><button className="back-link" type="button" onClick={() => setPaymentStarted(false)}>← Choose a different payment type</button><h2>{role === 'student' ? 'Student payment' : role === 'parent' ? 'Parent / guardian payment' : 'Sponsor payment'}</h2><form onSubmit={submitPayment}><label>{role === 'student' ? 'Student full name' : role === 'parent' ? 'Parent / guardian name' : 'Sponsor / donor name'}<input required value={payment.payerName} onChange={(e) => update('payerName', e.target.value)} placeholder={role === 'student' ? 'Your full name' : role === 'parent' ? 'e.g. Jean Uwase' : 'e.g. Bright Future Foundation'} /></label><label>Student number<input required value={payment.studentNumber} onChange={(e) => update('studentNumber', e.target.value)} placeholder="e.g. EDU-2026-001" /></label>{role !== 'student' && <label>Beneficiary student full name<input required value={payment.beneficiaryName} onChange={(e) => update('beneficiaryName', e.target.value)} placeholder="e.g. Aline Uwase" /></label>}<label>School / institution<input required value={payment.school} onChange={(e) => update('school', e.target.value)} placeholder="e.g. Kigali Academy" /></label><label>Amount (XLM)<input required min="0.0000001" step="0.0000001" type="number" value={payment.amount} onChange={(e) => update('amount', e.target.value)} placeholder="25" /></label><label>School wallet address<input required value={payment.receiver || wallet} onChange={(e) => update('receiver', e.target.value)} placeholder="G… 56-character Testnet address" /></label><label>Payment note<textarea value={payment.memo} onChange={(e) => update('memo', e.target.value)} /></label><button disabled={busy} type="submit">{busy ? 'Submitting to Testnet…' : 'Submit Testnet payment'}</button></form>{notice && <div className={submitted ? 'message' : 'error'}>{notice}</div>}</section><section className="card qr-card"><div className="qr-top"><div><span className="status">REQUEST REFERENCE</span><h2>{reference}</h2></div><button className="icon-button" onClick={() => setReference(newReference())}>New</button></div><div className="qr"><QRCodeSVG value={paymentLink} size={210} aria-label="Shareable payment QR code" /><p>{payment.amount || '0'} XLM · {payment.studentNumber || 'Student number'}</p><small>{paymentLink}</small></div><div className="qr-actions"><button className="secondary" onClick={() => { navigator.clipboard?.writeText(paymentLink); setNotice('Payment link copied.') }}>Copy payment link</button><button className="ghost" onClick={() => navigator.share?.({ title: 'EduPay payment request', url: paymentLink })}>Share</button></div><div className="invoice"><span className="status">QR VALID FOR THIS REQUEST</span><p>{payment.school || 'School name pending'}</p><small>Student number: {payment.studentNumber || 'pending'}. Hash appears after Testnet submission.</small></div></section></div></div>}
    {page === 'activity' && <div className="page-heading"><p className="eyebrow">VERIFIABLE ACTIVITY</p><h1>Payment history.</h1><p>Every confirmed payment links to Stellar Expert.</p><section className="card table-card">{transactions.length === 0 ? <div className="empty"><h2>No payments yet</h2><p>Create a payment and submit it with the Testnet API.</p><button onClick={() => startPayment()}>Create first payment</button></div> : <div className="transactions">{transactions.map((tx) => <article key={tx.hash}><div><span className="success-dot">●</span><strong>{tx.amount} XLM</strong><small>{new Date(tx.date).toLocaleString()} · {tx.reference}</small></div><div className="tx-right"><span>{tx.status}</span><a href={`${EXPLORER}${tx.hash}`} target="_blank" rel="noreferrer">{tx.hash.slice(0, 10)}… ↗</a></div></article>)}</div>}</section></div>}
    {page === 'wallet' && <div className="page-heading"><p className="eyebrow">SCHOOL WALLET</p><h1>Where should payments arrive?</h1><p>Use a Stellar Testnet account for this demo. Never paste a secret key into EduPay.</p><section className="card wallet-card"><h2>Destination wallet</h2><label>Public Stellar address<input value={wallet} onChange={(e) => { setWallet(e.target.value); localStorage.setItem('edupay-school-wallet', e.target.value) }} placeholder="G… 56-character public address" /></label><div className="wallet-actions"><button onClick={() => setNotice(wallet && wallet.length === 56 ? 'Wallet saved.' : 'Please enter a valid Stellar public address.')}>Save wallet</button><a href="https://laboratory.stellar.org/#account-creator?network=test" target="_blank" rel="noreferrer">Get a Testnet wallet ↗</a></div><div className="message"><strong>How to fund it:</strong> Create a Testnet account in Stellar Laboratory, copy its public address, then fund it with Friendbot. EduPay only needs the public address; the signing secret stays on the backend.</div>{notice && <div className="message">{notice}</div>}</section></div>}
  </main><footer className="app-footer">EduPay Africa · Stellar Testnet · <a href="https://stellar.expert/explorer/testnet" target="_blank" rel="noreferrer">Verify on Explorer ↗</a></footer></div>
}

export default App
