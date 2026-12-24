use crate::ids::CLOUDSHIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cloudshift: Exile target creature you control, then return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLOUDSHIFT, "Cloudshift", "{W}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // "That card": the object it became in exile (400.7j); a
            // token stays in exile instead (111.8).
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
