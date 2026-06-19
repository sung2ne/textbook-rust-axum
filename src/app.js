const express = require('express');
const cors = require('cors');
const morgan = require('morgan');
const rateLimit = require('express-rate-limit');
const { errorHandler } = require('./middleware/errorHandler');

const authRoutes = require('./routes/auth');
const postRoutes = require('./routes/posts');
const commentRoutes = require('./routes/comments');
const meRoutes = require('./routes/me');

const app = express();

// 미들웨어
app.use(cors());
app.use(morgan('dev'));
app.use(express.json());
app.use(rateLimit({ windowMs: 15 * 60 * 1000, max: 100 }));

// 라우트
app.use('/', authRoutes);
app.use('/posts', postRoutes);
app.use('/posts', commentRoutes);
app.use('/', meRoutes);

// 에러 핸들러 (반드시 마지막)
app.use(errorHandler);

module.exports = app;
