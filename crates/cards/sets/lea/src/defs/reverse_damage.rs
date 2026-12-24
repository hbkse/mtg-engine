use crate::ids::REVERSE_DAMAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reverse Damage: The next time a source of your choice would deal damage to you this turn, prevent that damage. You gain life equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERSE_DAMAGE, "Reverse Damage", "{1}{W}{W}").spell(
        vec![],
        Effect::prevent_next_from_chosen_source(
            ObjectFilter::permanent(),
            Some(Effect::GainLife {
                player: PlayerRef::Controller,
                amount: mtg_engine_core::effect::Amount::EventAmount,
            }),
        ),
    )
}
