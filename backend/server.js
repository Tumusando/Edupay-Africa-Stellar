const path = require('path');
require('dotenv').config({ path: path.join(__dirname, '.env') });
require('dotenv').config({ path: path.join(__dirname, '..', '.env') });
const express = require('express');
const cors = require('cors');
const bodyParser = require('body-parser');
const stellarRoutes = require('./routes/stellar');

const app = express();
app.use(cors());
app.use(bodyParser.json());

app.use("/api/stellar", stellarRoutes);

const PORT = process.env.PORT || 5000;
if (require.main === module) {
  console.log(`PAYER_SECRET configured: ${Boolean(process.env.PAYER_SECRET)}`);
  app.listen(PORT, () => console.log(`🚀 Backend running on http://localhost:${PORT}`));
}

module.exports = app;
