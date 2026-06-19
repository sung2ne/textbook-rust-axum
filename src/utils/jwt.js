const jwt = require('jsonwebtoken');

const generateToken = (user) => {
  const payload = {
    sub: String(user.id),
    email: user.email,
    role: user.role,
  };

  return jwt.sign(payload, process.env.JWT_SECRET, {
    expiresIn: '24h',
  });
};
