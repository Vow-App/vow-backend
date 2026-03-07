# CI/CD Updates for GraphQL Integration

## Overview

This document describes the comprehensive CI/CD updates made to support the new GraphQL API layer alongside the existing REST API.

## 🚀 New CI Jobs Added

### 1. `graphql_tests` - GraphQL-Specific Testing

**Purpose**: Dedicated testing for GraphQL functionality

**Features**:
- GraphQL schema validation
- Query and mutation testing
- WebSocket subscription testing
- Load testing for GraphQL endpoints
- Performance benchmarking

**Environment Variables**:
```bash
DATABASE_URL=postgresql://postgres:postgres@localhost:5432/vow
REDIS_URL=redis://localhost:6379
JWT_SECRET=test_jwt_secret_for_ci_only
JWT_REFRESH_SECRET=test_refresh_jwt_secret_for_ci_only
```

**Test Coverage**:
- Schema validation with `graphql-cli`
- Query execution testing
- Mutation testing with validation
- WebSocket connection testing
- Load testing (10 concurrent requests)

### 2. `performance_tests` - Performance Benchmarking

**Purpose**: Performance testing for GraphQL and REST APIs

**Tools Used**:
- `cargo-criterion` for micro-benchmarks
- `cargo-flamegraph` for profiling
- Custom performance metrics

**Test Categories**:
- GraphQL resolver performance
- DataLoader batching efficiency
- Memory usage stability
- Query complexity impact

### 3. `integration_tests` - End-to-End Testing

**Purpose**: Full integration testing between REST and GraphQL APIs

**Features**:
- Cross-API compatibility testing
- End-to-end user flow testing
- WebSocket subscription testing
- API consistency validation

**Test Scenarios**:
- User creation via REST, login via GraphQL
- Data structure comparison between APIs
- Performance comparison
- Real-time feature testing

### 4. `security_tests` - Security Validation

**Purpose**: Security testing for GraphQL layer

**Security Tests**:
- SQL injection protection
- Query depth/complexity limiting
- Input validation
- Authentication/authorization testing
- JWT token security
- XSS protection
- Rate limiting simulation

## 📊 Enhanced Main Job (`lint_test`)

### New Test Categories Added:

1. **GraphQL Integration Tests**
   ```bash
   cargo nextest run --package common --lib graphql::tests
   ```

2. **GraphQL Schema Validation**
   ```bash
   cargo run --bin graphql-schema-validator
   ```

3. **DataLoader Performance Tests**
   ```bash
   cargo nextest run --package common --lib graphql::dataloaders::tests
   ```

4. **Authentication Flow Tests**
   ```bash
   cargo nextest run --package common --lib jwt::tests
   ```

5. **Repository Layer Tests**
   ```bash
   cargo nextest run --package common --lib repositories::tests
   ```

6. **Service Layer Tests**
   ```bash
   cargo nextest run --package common --lib services::tests
   ```

### Enhanced Coverage Requirements:

- **General Coverage**: 70% threshold
- **GraphQL Coverage**: 80% threshold (higher due to new code)

## 🐳 Docker Build Updates

### New Services Added:

```yaml
matrix:
  service:
    - graphql-api
    - graphql-gateway
    # ... existing services
```

### Dockerfile Support:
- `./services/graphql/api/Dockerfile`
- `./services/graphql/gateway/Dockerfile`

## 🧪 Test Structure

### GraphQL Tests (`crates/common/src/graphql/tests/`)

```
tests/
├── mod.rs                    # Test module exports
├── integration_tests.rs      # Integration tests
├── performance_tests.rs      # Performance benchmarks
├── security_tests.rs         # Security validation
├── load_tests.rs            # Load/stress testing
├── user_tests.rs            # User-specific tests
├── matching_tests.rs        # Matching-specific tests
└── auth_tests.rs            # Authentication tests
```

### Test Categories:

#### 1. **Integration Tests**
- Basic query/mutation execution
- Schema validation
- Error handling
- Type safety

#### 2. **Performance Tests**
- Query execution time
- DataLoader batching
- Memory usage
- Concurrent request handling

#### 3. **Security Tests**
- SQL injection protection
- Query complexity limits
- Authentication validation
- Input sanitization

#### 4. **Load Tests**
- Concurrent request handling
- Ramp-up load testing
- Sustained load testing
- Stress testing

## 🔧 Configuration Updates

### Environment Variables Added:

```yaml
env:
  JWT_SECRET: test_jwt_secret_for_ci_only
  JWT_REFRESH_SECRET: test_refresh_jwt_secret_for_ci_only
```

### Service Dependencies:

- **PostgreSQL**: PostGIS 16-3.4 with health checks
- **Redis**: Redis 7 for caching and sessions
- **GraphQL Server**: Started for integration tests

## 📈 Performance Benchmarks

### GraphQL Performance Targets:

| Metric | Target | Measurement |
|--------|--------|-------------|
| Simple Query | < 100ms | `__typename` query |
| Complex Query | < 500ms | Full match query |
| Mutation | < 200ms | User signup |
| Concurrent Load | < 1000ms | 50 concurrent requests |
| Memory Stability | Stable | 10 iterations |

### DataLoader Benchmarks:

| Loader | Batch Size | Target Time |
|--------|------------|-------------|
| UserLoader | 10 users | < 100ms |
| ProfileLoader | 10 profiles | < 100ms |
| MatchLoader | 10 matches | < 100ms |
| MessageLoader | 10 messages | < 100ms |

## 🔒 Security Testing

### Security Validations:

1. **SQL Injection Protection**
   - Malicious query parameters
   - Union-based injection attempts
   - Comment-based injection attempts

2. **Query Complexity Limits**
   - Deep nested queries (>10 levels)
   - High complexity queries (>1000 points)
   - Large response sizes

3. **Input Validation**
   - XSS attempts in user input
   - Extremely long inputs
   - Invalid data formats

4. **Authentication Security**
   - JWT token validation
   - Token tampering detection
   -Expired token handling

## 🚀 Load Testing Scenarios

### Test Scenarios:

1. **Concurrent Simple Queries**
   - 50 concurrent `__typename` queries
   - Success rate: 100%
   - Average time: < 100ms

2. **Concurrent Complex Queries**
   - 20 concurrent match queries
   - Success rate: ≥ 80%
   - Average time: < 1000ms

3. **Ramp-up Load Test**
   - 10 steps from 10 to 100 concurrent requests
   - Graceful performance degradation
   - Success rate: ≥ 70%

4. **Sustained Load Test**
   - 20 concurrent requests for 5 seconds
   - Success rate: ≥ 80%
   - Requests/sec: ≥ 10

## 📊 Test Reports

### Coverage Reports:

- **General Coverage**: Generated with `cargo llvm-cov`
- **GraphQL Coverage**: Separate 80% threshold
- **Performance Reports**: Criterion benchmarks
- **Security Reports**: Custom security test results

### Artifacts:

- Test results in JSON format
- Performance benchmark reports
- Coverage HTML reports
- Security scan results

## 🔄 CI Pipeline Flow

```mermaid
graph TD
    A[Push/PR] --> B[lint_test]
    A --> C[graphql_tests]
    A --> D[performance_tests]
    A --> E[integration_tests]
    A --> F[security_tests]
    A --> G[trivy]
    A --> H[docker_build]
    
    B --> I[Coverage Report]
    C --> J[GraphQL Results]
    D --> K[Performance Report]
    E --> L[Integration Results]
    F --> M[Security Report]
    G --> N[Vulnerability Scan]
    H --> O[Docker Images]
    
    I --> P[Success/Failure]
    J --> P
    K --> P
    L --> P
    M --> P
    N --> P
    O --> P
```

## 🎯 Success Criteria

### Job Success Requirements:

1. **lint_test**: All tests pass, coverage ≥ 70%
2. **graphql_tests**: All GraphQL tests pass
3. **performance_tests**: Performance targets met
4. **integration_tests**: Cross-API compatibility verified
5. **security_tests**: All security validations pass
6. **trivy**: No critical/high vulnerabilities
7. **docker_build**: All services build successfully

### Quality Gates:

- **Code Quality**: No clippy warnings
- **Format**: Proper Rust formatting
- **Tests**: All test categories pass
- **Security**: No security vulnerabilities
- **Performance**: Benchmarks within targets

## 🛠️ Local Development

### Running Tests Locally:

```bash
# Run all tests
cargo test --all

# Run GraphQL tests only
cargo test --package common --lib graphql::tests

# Run performance tests
cargo criterion --package common --lib graphql::tests::performance

# Run security tests
cargo test --package common --lib security::tests

# Run with coverage
cargo llvm-cov --all --fail-under-lines 70
```

### GraphQL Testing:

```bash
# Start GraphQL server
cargo run --bin graphql-server

# Run schema validation
curl -X POST http://localhost:8080/graphql/schema -o schema.graphql

# Test queries
curl -X POST http://localhost:8080/graphql \
  -H "Content-Type: application/json" \
  -d '{"query": "{ __schema { types { name } } }"}'
```

## 📝 Notes

### Test Database:
- Uses PostgreSQL with PostGIS extension
- Automatic migration setup
- Isolated test environment

### Performance Baselines:
- Established from current performance metrics
- Monitored for regressions
- Updated as needed

### Security Scanning:
- Trivy for filesystem scanning
- Custom security test suite
- Dependency vulnerability checking

This comprehensive CI/CD setup ensures the GraphQL API maintains the same quality and security standards as the existing REST API while providing additional performance and functionality testing.
