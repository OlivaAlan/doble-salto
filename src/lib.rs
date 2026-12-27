//! Doble salto: un salto extra en el aire por cada vez que se deja el suelo.
//! Solo cambia la velocidad vertical. El daño de caída sigue como en el juego normal.
use mod_api::{Hooks, HostSide, PlayerTickPreEvent};
use std::sync::Mutex;

/// Velocidad de un salto normal, en bloques por tick.
const IMPULSO: f64 = 0.42;

#[derive(Default)]
struct Estado {
    tecla_antes: bool,
    ticks_en_aire: u32,
    usado: bool,
}

#[derive(Default)]
pub struct Mod {
    estado: Mutex<Estado>,
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn player_tick_pre(&self, host: HostSide<'_>, event: &mut PlayerTickPreEvent) {
        let HostSide::Client(host) = host else { return };
        if host.local_player() != Some(event.player) {
            return;
        }
        let Ok(mut e) = self.estado.lock() else { return };
        let tecla = host.playing()
            && matches!(host.mapping_physical_down("key.jump"), Ok(Some(true)));
        let pulsada = tecla && !e.tecla_antes;
        e.tecla_antes = tecla;

        let cuerpo = event.player.entity();
        let apoyado = host.local_is_on_ground()
            || host.local_is_flying()
            || host.local_is_fall_flying()
            || host.local_is_swimming()
            || host.entity_is_in_water(cuerpo) == Some(true)
            || host.entity_is_in_lava(cuerpo) == Some(true)
            || host.entity_is_passenger(cuerpo) == Some(true)
            || host.living_is_climbing(event.player.living()) == Some(true);
        if apoyado {
            e.ticks_en_aire = 0;
            e.usado = false;
            return;
        }
        e.ticks_en_aire += 1;
        // El primer tick en el aire es el salto normal. En creativo, Espacio doble es volar.
        if !pulsada || e.usado || e.ticks_en_aire < 2 || event.player.is_creative(host) == Some(true) {
            return;
        }
        // Con elytra puesta, Espacio en el aire la abre: se respeta.
        if host
            .local_chest_armor()
            .is_some_and(|pieza| pieza.item().id(host) == "minecraft:elytra")
        {
            return;
        }
        if let Some([x, _, z]) = host.entity_velocity(cuerpo) {
            host.set_local_player_velocity([x, IMPULSO, z]);
            e.usado = true;
        }
    }
}
