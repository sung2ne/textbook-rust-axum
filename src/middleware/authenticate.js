const jwt = require('jsonwebtoken');

const authenticate = (req, res, next) => {
  const authHeader = req.headers.authorization;
  if (!authHeader || !authHeader.startsWith('Bearer ')) {
    return res.status(401).json({ error: '인증이 필요합니다' });
  }

  const token = authHeader.split(' ')[1];
  try {
    const decoded = jwt.verify(token, process.env.JWT_SECRET);
    req.user = decoded;  // req에 사용자 정보 부착
    next();              // 다음 미들웨어로 진행
  } catch (err) {
    return res.status(401).json({ error: '유효하지 않은 토큰입니다' });
  }
};
