use crate::helpers::*;
use crate::ids::HOLLOWHEAD_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hollowhead Sliver: Sliver creatures you control have "{T}, Discard a card: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOWHEAD_SLIVER,
        "Hollowhead Sliver",
        "{2}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(vec![Cost::Tap, Cost::DiscardCard], vec![], Effect::draw(1))
                .with_text("{T}, Discard a card: Draw a card."),
        ),
    }))
}
