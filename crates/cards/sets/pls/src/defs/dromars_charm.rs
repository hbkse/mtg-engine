use crate::ids::DROMARS_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dromar's Charm: Choose one —
// • You gain 5 life.
// • Counter target spell.
// • Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DROMARS_CHARM, "Dromar's Charm", "{W}{U}{B}").modal(vec![
        (
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(5),
            },
        ),
        (vec![TargetSpec::spell()], Effect::counter(0)),
        (vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
    ])
}
