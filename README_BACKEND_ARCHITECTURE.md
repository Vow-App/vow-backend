# VOW Backend Architecture

## Overview

This document describes the complete backend architecture for the VOW dating platform, built with Rust and following clean architecture principles.

## Architecture Layers

### 1. Domain Layer (`src/domain/`)
- **Models**: Core business entities mapped exactly from database schema
- **Enums**: All database enum types with proper SQLx integration
- **Purpose**: Contains business logic and domain rules, independent of external concerns

### 2. Repository Layer (`src/repositories/`)
- **Data Access**: Encapsulates all database operations using SQLx
- **Compile-time Queries**: Uses SQLx's compile-time checked queries for type safety
- **Connection Pooling**: Efficient database connection management
- **Purpose**: Bridges domain models with database persistence

### 3. Service Layer (`src/services/`)
- **Business Logic**: Implements use cases and orchestrates repositories
- **Domain Rules**: Enforces business constraints and validation
- **Transaction Management**: Handles complex business operations
- **Purpose**: Application-specific business logic

### 4. Controller Layer (`src/controllers/`)
- **HTTP Endpoints**: Axum handlers for REST API
- **Request/Response**: Maps HTTP requests to service calls
- **Validation**: Input validation using validator crate
- **Purpose**: HTTP interface layer

### 5. DTO Layer (`src/dto/`)
- **Requests**: Input validation structures
- **Responses**: Output serialization structures
- **Type Safety**: Strong typing for API contracts
- **Purpose**: Data transfer objects for API communication

## Key Features

### Database Integration
- **PostgreSQL**: Primary database with PostGIS for geospatial queries
- **SQLx**: Type-safe async database access
- **Migrations**: Version-controlled schema changes
- **Connection Pooling**: Efficient connection management

### Authentication & Authorization
- **JWT Tokens**: Secure token-based authentication
- **Middleware**: Request authentication and authorization
- **Token Refresh**: Secure token renewal mechanism
- **Password Security**: Argon2 hashing for passwords

### Error Handling
- **Centralized**: Comprehensive error type system
- **HTTP Mapping**: Proper HTTP status codes
- **Logging**: Structured error logging
- **User-friendly**: Clear error messages

### Performance
- **Async**: Non-blocking I/O throughout
- **Connection Pooling**: Database connection reuse
- **Caching**: Redis integration for performance
- **Pagination**: Efficient large dataset handling

## API Structure

### Authentication Endpoints
- `POST /api/v1/auth/signup` - User registration
- `POST /api/v1/auth/login` - User login
- `POST /api/v1/auth/reset-password` - Password reset
- `POST /api/v1/auth/verify/:user_id` - Email verification

### User Management
- `GET /api/v1/users/me` - Get current user
- `PUT /api/v1/users/me` - Update user profile
- `GET /api/v1/users/:user_id` - Get user by ID
- `PUT /api/v1/users/me/location` - Update user location
- `GET /api/v1/users/me/wallet` - Get user wallet
- `GET /api/v1/users/me/quota` - Get daily quota

### Matching System
- `POST /api/v1/matching/swipe` - Perform swipe action
- `POST /api/v1/matching/super-like/:target_id` - Send super like
- `GET /api/v1/matching/` - Get user matches
- `GET /api/v1/matching/discovery` - Get discovery candidates
- `GET /api/v1/matching/top-picks` - Get top picks
- `POST /api/v1/matching/boost` - Boost profile visibility

### Profile Management
- `GET /api/v1/profiles/me` - Get user profile
- `PUT /api/v1/profiles/me` - Update profile
- `PUT /api/v1/profiles/me/habits` - Update habits
- `PUT /api/v1/profiles/me/lifestyle` - Update lifestyle preferences
- `PUT /api/v1/profiles/me/settings` - Update app settings
- `GET /api/v1/profiles/search` - Search profiles

## Database Schema

### Core Tables
- `users` - User accounts and authentication
- `profiles` - User profile information
- `matches` - Match relationships between users
- `actions` - User interactions (likes, passes, etc.)
- `messages` - Chat messages between matched users

### Supporting Tables
- `media` - User photos and videos
- `subscriptions` - Premium subscription management
- `user_wallets` - In-app currency and features
- `daily_quotas` - Daily usage limits
- `blocked_contacts` - Blocked user contacts

## Security Features

### Authentication
- **JWT Tokens**: Secure token-based authentication
- **Password Hashing**: Argon2 with proper salting
- **Token Expiration**: Configurable token lifetimes
- **Refresh Tokens**: Secure token renewal

### Authorization
- **Role-based**: User permission management
- **Resource Ownership**: Users can only access their data
- **API Rate Limiting**: Prevent abuse
- **CORS**: Proper cross-origin resource sharing

### Data Protection
- **Input Validation**: Comprehensive request validation
- **SQL Injection Prevention**: Parameterized queries
- **XSS Protection**: Proper output encoding
- **Privacy**: Sensitive data protection

## Performance Optimizations

### Database
- **Connection Pooling**: Efficient connection reuse
- **Query Optimization**: Indexed queries and proper joins
- **Geospatial Queries**: PostGIS for location-based searches
- **Pagination**: Efficient large dataset handling

### Caching
- **Redis Integration**: Frequently accessed data caching
- **Session Storage**: Fast session management
- **Rate Limiting**: Distributed rate limiting
- **Cache Invalidation**: Smart cache management

### Async Processing
- **Non-blocking I/O**: All database operations are async
- **Concurrent Processing**: Parallel request handling
- **Background Jobs**: Async task processing
- **Resource Management**: Efficient resource utilization

## Monitoring & Observability

### Logging
- **Structured Logging**: JSON-formatted logs
- **Error Tracking**: Comprehensive error logging
- **Performance Metrics**: Request timing and throughput
- **Security Events**: Authentication and authorization logs

### Metrics
- **Prometheus Integration**: Application metrics
- **Health Checks**: Service health monitoring
- **Performance Monitoring**: Response time tracking
- **Resource Usage**: Memory and CPU monitoring

## Development Workflow

### Code Organization
- **Modular Design**: Clear separation of concerns
- **Type Safety**: Strong typing throughout
- **Error Handling**: Comprehensive error management
- **Testing**: Unit and integration test support

### Development Tools
- **Hot Reloading**: Development server with auto-reload
- **Database Migrations**: Version-controlled schema changes
- **API Documentation**: OpenAPI/Swagger integration
- **Code Quality**: Linting and formatting

## Deployment

### Containerization
- **Docker Support**: Multi-stage Docker builds
- **Environment Configuration**: Flexible environment setup
- **Health Checks**: Container health monitoring
- **Resource Limits**: Proper resource allocation

### Scalability
- **Horizontal Scaling**: Stateless application design
- **Load Balancing**: Multiple instance support
- **Database Scaling**: Read replicas and connection pooling
- **Caching Layer**: Distributed caching support

This architecture provides a solid foundation for a scalable, secure, and maintainable dating platform backend.
