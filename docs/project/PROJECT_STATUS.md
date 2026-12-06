# Tachyon Fork — Project Status

Last updated: 2026-12-06 (UTC)

## Integration

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Local integration base: `18a860153691daec04fa46938cf64f941079d01f`.
- Store/REST/UCI candidate (#286): `d004375d98d2fa8220f97b8c6f3e0a250df953f4`.
- Runtime/build candidate (#273): still requires reconciliation and qualification.
- The first merge has been prepared, but UBUS conflict resolution and full build qualification are still pending.
- Historical #44 was archived and its remote branch removed; retain its bundle until functional carry-over is verified.

## Architecture boundary

Use one revision-checked Store transaction path and one state-aware JSON/UCI publisher. Preserve the lock ordering and cancellation contract in `ENGINEERING_NOTES.md`. Preserve narrow read projections, Full/Light behavior and generated package inputs. Do not modify Tachyon Core, the live router or deployed packages.

## Evidence and promotion

Historical CI results qualify only their exact commits; they do not qualify this integration. The parent commits retain the historical project logs. Complete both merges, check the exact combined tree, then promote to `product` and remove temporary branches only when their history and functionality are preserved. No production deployment or measured performance improvement is claimed.
