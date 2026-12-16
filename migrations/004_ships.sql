-- Up
-- Ships table for persistent ship data (P018)
CREATE TABLE ships (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    player_profile_id UUID NOT NULL REFERENCES player_profiles(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    ship_type TEXT NOT NULL DEFAULT 'default',
    -- Persistent ship state (last saved position, velocity, rotation)
    pos_x DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    pos_y DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    vel_x DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    vel_y DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    rotation DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Down
DROP TABLE IF EXISTS ships;
