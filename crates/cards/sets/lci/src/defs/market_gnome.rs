use crate::ids::MARKET_GNOME;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Market Gnome: When this creature dies, you gain 1 life and draw a card.
// When this creature is exiled from the battlefield while you're activating a craft ability, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    let gain_and_draw = || Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]);
    CardDefinition::creature(MARKET_GNOME, "Market Gnome", "{W}", &["Gnome"], 0, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(gain_and_draw())
                .with_text("When this creature dies, you gain 1 life and draw a card."),
        )
        // Rule 702.167a: exiled paying a craft ability's costs.
        .with_ability(
            Ability::triggered(
                Trigger::exiled_while_crafting(ObjectFilter::attached_self()),
                vec![],
                gain_and_draw(),
            )
            .with_text("When this creature is exiled from the battlefield while you're activating a craft ability, you gain 1 life and draw a card."),
        )
}
