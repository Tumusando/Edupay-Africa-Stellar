const express = require('express');
const { Horizon, Keypair, Networks, TransactionBuilder, Operation, Asset, Memo } = require('@stellar/stellar-sdk');

const router = express.Router();
const server = new Horizon.Server(process.env.STELLAR_HORIZON_URL || 'https://horizon-testnet.stellar.org');
const networkPassphrase = process.env.STELLAR_NETWORK_PASSPHRASE || Networks.TESTNET;
const transactions = [];

router.get('/history', (_req, res) => res.json({ success: true, payments: transactions }));

router.post('/pay', async (req, res) => {
  const { toPublicKey, amount, memo } = req.body || {};
  if (!toPublicKey || !/^G[A-Z2-7]{55}$/.test(toPublicKey) || !Number.isFinite(Number(amount)) || Number(amount) <= 0) {
    return res.status(400).json({ success: false, message: 'A valid Stellar destination and positive amount are required.' });
  }
  if (!process.env.PAYER_SECRET) {
    return res.status(503).json({ success: false, message: 'Testnet is not configured: set PAYER_SECRET on the backend.' });
  }
  try {
    const source = Keypair.fromSecret(process.env.PAYER_SECRET);
    const account = await server.loadAccount(source.publicKey());
    const transaction = new TransactionBuilder(account, { fee: await server.fetchBaseFee(), networkPassphrase })
      .addOperation(Operation.payment({ destination: toPublicKey, asset: Asset.native(), amount: Number(amount).toFixed(7) }))
      .addMemo(Memo.text(String(memo || 'EduPay payment').slice(0, 28)))
      .setTimeout(180)
      .build();
    transaction.sign(source);
    const result = await server.submitTransaction(transaction);
    const payment = { hash: result.hash, date: result.created_at || new Date().toISOString(), status: 'Confirmed on Testnet', receiver: toPublicKey, amount: String(amount) };
    transactions.unshift(payment);
    return res.json({ success: true, data: payment });
  } catch (error) {
    console.error('Stellar payment failed:', error.response?.data || error.message);
    return res.status(502).json({ success: false, message: 'Stellar rejected the payment. Check that the payer account is funded on Testnet.' });
  }
});

module.exports = router;
