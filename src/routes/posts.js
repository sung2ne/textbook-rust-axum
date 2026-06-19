const express = require('express');
const router = express.Router();
const { Post, User, Comment } = require('../models');
const { authenticate } = require('../middleware/authenticate');

// 게시글 목록
router.get('/', async (req, res, next) => {
  try {
    const page = parseInt(req.query.page) || 1;
    const limit = parseInt(req.query.limit) || 10;
    const offset = (page - 1) * limit;

    const { count, rows } = await Post.findAndCountAll({
      include: [{ model: User, attributes: ['id', 'email', 'display_name'] }],
      order: [['created_at', 'DESC']],
      limit,
      offset,
    });

    res.json({
      posts: rows,
      total: count,
      page,
      total_pages: Math.ceil(count / limit),
    });
  } catch (err) {
    next(err);
  }
});

// 게시글 작성
router.post('/', authenticate, async (req, res, next) => {
  try {
    const { title, content } = req.body;
    if (!title || !content) {
      return res.status(400).json({ error: 'title과 content는 필수입니다' });
    }

    const post = await Post.create({
      title,
      content,
      author_id: req.user.id,
    });

    res.status(201).json(post);
  } catch (err) {
    next(err);
  }
});

module.exports = router;
