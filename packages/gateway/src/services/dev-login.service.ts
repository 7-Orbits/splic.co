/**
 * Local-development sign-in (`POST /auth/dev-login`).
 *
 * The website Console is strictly *login-only*: `auth.service.ts` never
 * creates users, and this module is the deliberate, narrow exception — it
 * exists because local environments have no registered Google identity to
 * link, so `completeLogin()` would always answer `account_not_registered`.
 *
 * It is gated three times before any of this runs:
 *
 *   1. `env.devLogin.enabled` — always false when `NODE_ENV=production`,
 *      opt-out via `DEV_LOGIN_ENABLED=false` elsewhere;
 *   2. the route answers 404 unless the client address is loopback
 *      (`auth.controller.devLogin`);
 *   3. the site only renders the dev control when `GET /auth/providers`
 *      reports it enabled.
 *
 * It reuses the real session machinery (`issueSession`), so a dev session is
 * indistinguishable from a Google-signed-in session: same opaque token,
 * same digest validation, same expiry/revocation semantics.
 */

import { getPool } from "../db/pool.ts";
import { AuthError } from "../errors.ts";
import {
  issueSession,
  type IssuedSession,
  type SessionMetadata,
} from "./session.service.ts";
import type { AuthUser } from "../types.ts";

export interface DevLoginResult extends IssuedSession {
  user: AuthUser;
}

interface UserRow {
  id: string;
  email: string;
  display_name: string | null;
  avatar_url: string | null;
  status: string;
  deleted_at: Date | null;
}

function toAuthUser(row: UserRow): AuthUser {
  return {
    id: row.id,
    email: row.email,
    name: row.display_name,
    avatarUrl: row.avatar_url,
  };
}

function assertActive(row: UserRow): void {
  if (row.status !== "active" || row.deleted_at !== null) {
    throw new AuthError(
      "account_unavailable",
      "Local dev user is not active",
    );
  }
}

/**
 * Find-or-create the local user for `email` and issue a real session.
 *
 * Matching uses the generated `email_normalized` column
 * (`lower(trim(email))`), so `Dev@Splic.local ` and `dev@splic.local` are
 * the same account. An existing suspended user is rejected instead of
 * silently reactivated; a soft-deleted but still `active` row is restored.
 */
export async function startDevLogin(
  email: string,
  displayName: string | null,
  metadata: SessionMetadata,
): Promise<DevLoginResult> {
  const pool = getPool();

  const existing = await pool.query<UserRow>(
    `SELECT id, email, display_name, avatar_url, status, deleted_at
       FROM users
      WHERE email_normalized = lower(trim($1))`,
    [email],
  );

  let row = existing.rows[0];

  if (row && row.status !== "active") {
    throw new AuthError(
      "account_unavailable",
      "Local dev user is not active",
    );
  }

  if (row && row.deleted_at !== null) {
    const restored = await pool.query<UserRow>(
      `UPDATE users
          SET deleted_at = NULL, updated_at = now()
        WHERE id = $1
        RETURNING id, email, display_name, avatar_url, status, deleted_at`,
      [row.id],
    );
    row = restored.rows[0] ?? row;
  }

  if (!row) {
    const inserted = await pool.query<UserRow>(
      `INSERT INTO users (email, display_name, status)
       VALUES ($1, $2, 'active')
       ON CONFLICT (email_normalized) DO UPDATE
          SET updated_at = now()
        RETURNING id, email, display_name, avatar_url, status, deleted_at`,
      [email.trim(), displayName],
    );
    row = inserted.rows[0];
  }

  if (!row) {
    throw new AuthError("auth_failed", "Could not resolve local dev user");
  }
  assertActive(row);

  const session = await issueSession(row.id, metadata);
  return { ...session, user: toAuthUser(row) };
}
