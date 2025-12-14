# Lumina API Documentation

Base URL: `/api/v1`

## Authentication

### Login
**POST** `/auth/login`

Returns a JWT token for accessing protected routes.

**Request Body:**
```json
{
  "username": "admin",
  "password": "password"
}
```

**Response (200 OK):**
```json
{
  "token": "ey...",
  "user": {
    "id": 1,
    "name": "admin"
  }
}
```

### Register
**POST** `/auth/register`

Register a new user.

**Request Body:**
```json
{
  "username": "newuser",
  "password": "password"
}
```

**Response (200 OK):** Same as Login.

---

## Media Library

### List Recent Items
**GET** `/media/recent`
**Headers:** `Authorization: Bearer <token>`

Returns a list of recently added media items.

**Response (200 OK):**
```json
[
  {
    "id": 1,
    "title": "Big Buck Bunny",
    "year": 2008,
    "poster_url": "https://..."
  }
]
```

### Get Item Details
**GET** `/media/:id`
**Headers:** `Authorization: Bearer <token>`

**Response (200 OK):**
```json
{
  "id": 1,
  "title": "Big Buck Bunny",
  "year": 2008,
  "poster_url": "https://...",
  "plot": "A large and lovable rabbit..."
}
```

---

## Streaming

### Master Playlist (HLS)
**GET** `/stream/:id/master.m3u8`

Returns the HLS master playlist. Supports query param auth for players that cannot send headers.

**Query Params:** `?token=<jwt_token>`

### Direct Play / Raw File
**GET** `/stream/:id/direct`

Serves the raw video file. Supports Range requests.

**Headers:** `Authorization: Bearer <token>`
**Query Params:** `?token=<jwt_token>`
