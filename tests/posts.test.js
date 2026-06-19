const request = require('supertest');
const app = require('../src/app');

describe('GET /posts', () => {
  it('should return post list', async () => {
    const res = await request(app)
      .get('/posts')
      .expect(200);

    expect(res.body.posts).toBeDefined();
    expect(Array.isArray(res.body.posts)).toBe(true);
    expect(res.body).toHaveProperty('total');
    expect(res.body).toHaveProperty('page');
  });
});
