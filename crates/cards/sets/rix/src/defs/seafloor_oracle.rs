use crate::ids::SEAFLOOR_ORACLE;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Seafloor Oracle: Whenever a Merfolk you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEAFLOOR_ORACLE,
        "Seafloor Oracle",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Merfolk").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a Merfolk you control deals combat damage to a player, draw a card."),
    )
}
