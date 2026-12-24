use crate::ids::URZAS_REBUFF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Urza's Rebuff: Choose one —
// • Counter target spell.
// • Tap up to two target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(URZAS_REBUFF, "Urza's Rebuff", "{1}{U}{U}").modal(vec![
        (vec![TargetSpec::spell()], Effect::counter(0)),
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::Tap(Objects::EachTarget),
        ),
    ])
}
