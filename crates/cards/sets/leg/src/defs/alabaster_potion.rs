use crate::ids::ALABASTER_POTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Alabaster Potion: Choose one —
// • Target player gains X life.
// • Prevent the next X damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALABASTER_POTION, "Alabaster Potion", "{X}{W}{W}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::X,
            },
        ),
        (
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::X),
        ),
    ])
}
