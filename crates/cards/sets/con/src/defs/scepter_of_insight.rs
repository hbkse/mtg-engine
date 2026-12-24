use crate::helpers::*;
use crate::ids::SCEPTER_OF_INSIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Scepter of Insight: {3}{U}, {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SCEPTER_OF_INSIGHT, "Scepter of Insight", "{1}{U}{U}").with_ability(
        Ability::activated(vec![mana("{3}{U}"), Cost::Tap], vec![], Effect::draw(1))
            .with_text("{3}{U}, {T}: Draw a card."),
    )
}
