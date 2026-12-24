use crate::ids::WARMTH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Warmth: Whenever an opponent casts a red spell, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WARMTH, "Warmth", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever an opponent casts a red spell, you gain 2 life."),
    )
}
