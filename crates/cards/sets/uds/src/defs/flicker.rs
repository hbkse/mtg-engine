use crate::ids::FLICKER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flicker: Exile target nontoken permanent, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLICKER, "Flicker", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().token(false))],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            Effect::PutOntoBattlefield {
                what: Objects::named("exiled"),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
