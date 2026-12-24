use crate::ids::MOONLIT_WAKE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Moonlit Wake: Whenever a creature dies, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MOONLIT_WAKE, "Moonlit Wake", "{2}{W}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature dies, you gain 1 life."),
    )
}
