use crate::ids::IMPS_MISCHIEF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Imp's Mischief: Change the target of target spell with a single target. You lose life equal to that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPS_MISCHIEF, "Imp's Mischief", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell().with_single_target(),
        )],
        Effect::seq(vec![
            Effect::change_target(0),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
