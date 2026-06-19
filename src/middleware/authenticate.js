const decoded = jwt.verify(token, process.env.JWT_SECRET);
// decoded = { sub: '1', email: 'alice@...', role: 'user', exp: 1234567890, iat: 1234567800 }
req.user = decoded;
