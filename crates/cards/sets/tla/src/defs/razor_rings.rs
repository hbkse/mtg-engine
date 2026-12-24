use crate::ids::RAZOR_RINGS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Razor Rings: Razor Rings deals 4 damage to target attacking or blocking creature. You gain life equal to the excess damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAZOR_RINGS, "Razor Rings", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::seq(vec![
            Effect::damage(4, 0).named("damaged"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::excess_named("damaged"),
            },
        ]),
    )
}
