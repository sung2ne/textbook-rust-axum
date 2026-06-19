app.use(cors());           // 1번째 실행
app.use(morgan('dev'));    // 2번째 실행
app.use(express.json());   // 3번째 실행
app.use(rateLimit({...})); // 4번째 실행
// ... 라우트 핸들러
app.use(errorHandler);     // 에러 시 실행 (마지막)
