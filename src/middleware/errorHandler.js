const errorHandler = (err, req, res, next) => {
  console.error(err.stack);

  if (err.name === 'SequelizeValidationError') {
    return res.status(400).json({
      error: 'validation_error',
      message: err.errors.map(e => e.message).join(', '),
    });
  }

  if (err.name === 'SequelizeUniqueConstraintError') {
    return res.status(409).json({
      error: 'conflict',
      message: '이미 존재하는 데이터입니다',
    });
  }

  if (err.name === 'JsonWebTokenError') {
    return res.status(401).json({
      error: 'unauthorized',
      message: '유효하지 않은 토큰입니다',
    });
  }

  res.status(500).json({
    error: 'internal_server_error',
    message: '서버 내부 오류가 발생했습니다',
  });
};
