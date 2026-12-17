use mod_api::{self, ClientHost, Flow, Hooks, RenderFramePreEvent, RenderLivingPreEvent};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Máximo de entidades vivas dibujadas por frame.
const MAX_CRIATURAS: usize = 32;

/// Umbrales de distancia en bloques para calidad graduada (LOD / Mipmap).
const DISTANCIA_ALTA: f32 = 16.0;
const DISTANCIA_MEDIA: f32 = 32.0;
const DISTANCIA_BAJA: f32 = 64.0;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum NivelDetalle {
    Alta,     // 100% resolución (cerca del jugador)
    Media,    // 50% resolución
    Baja,     // 25% resolución
    Omitir,   // Demasiado lejos: se cancela el renderizado
}

#[derive(Default)]
struct FpsBoost {
    dibujadas: AtomicUsize,
}

impl FpsBoost {
    #[inline(always)]
    fn reiniciar_contador(&self) {
        self.dibujadas.store(0, Ordering::Relaxed);
    }

    #[inline(always)]
    fn intentar_reservar_cupo(&self) -> bool {
        if self.dibujadas.load(Ordering::Relaxed) >= MAX_CRIATURAS {
            return false;
        }

        self.dibujadas
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |actual| {
                if actual < MAX_CRIATURAS {
                    actual.checked_add(1)
                } else {
                    None
                }
            })
            .is_ok()
    }

    /// Calcula el nivel de detalle graduado según la distancia al jugador.
    /// Usa distancia al cuadrado para evitar calcular raíz cuadrada (sqrt) en cada frame.
    #[inline(always)]
    #[allow(dead_code)]
    fn nivel_por_distancia_sq(dist_sq: f32) -> NivelDetalle {
        if dist_sq <= DISTANCIA_ALTA * DISTANCIA_ALTA {
            NivelDetalle::Alta
        } else if dist_sq <= DISTANCIA_MEDIA * DISTANCIA_MEDIA {
            NivelDetalle::Media
        } else if dist_sq <= DISTANCIA_BAJA * DISTANCIA_BAJA {
            NivelDetalle::Baja
        } else {
            NivelDetalle::Omitir
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for FpsBoost {
    #[inline(always)]
    fn render_frame_pre(&self, _host: &dyn ClientHost, _event: &mut RenderFramePreEvent<'_>) {
        self.reiniciar_contador();
    }

    #[inline(always)]
    fn render_living_pre(
        &self,
        _host: &dyn ClientHost,
        _event: &mut RenderLivingPreEvent<'_>,
    ) -> Flow {
        // NOTA: Si tu versión de `mod_api` expone la distancia o posición en `_event`
        // (por ejemplo `_event.distance_sq()` o `entity_pos` + `camera_pos`),
        // aquí es donde se llama a `Self::nivel_por_distancia_sq(dist_sq)` para:
        // - `Alta / Media / Baja`: aplicar el nivel de mipmap / resolución.
        // - `Omitir`: devolver `Flow::Cancel` directamente.
        if self.intentar_reservar_cupo() {
            Flow::Continue
        } else {
            Flow::Cancel
        }
    }
}
