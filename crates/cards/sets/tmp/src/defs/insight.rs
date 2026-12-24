use crate::ids::INSIGHT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Insight: Whenever an opponent casts a green spell, you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(INSIGHT, "Insight", "{2}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::Green)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent casts a green spell, you draw a card."),
    )
}
