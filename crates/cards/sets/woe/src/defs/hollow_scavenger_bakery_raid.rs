use crate::helpers::*;
use crate::ids::HOLLOW_SCAVENGER_BAKERY_RAID;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hollow Scavenger: {1}, Sacrifice a Food: This creature gets +2/+2 until end of turn. Activate only once each turn.
// // Bakery Raid: Create a Food token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOW_SCAVENGER_BAKERY_RAID,
        "Hollow Scavenger",
        "{2}{G}",
        &["Wolf"],
        3,
        2,
    )
    .with_ability(
        Ability::activated_once_per_turn(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control()),
            ],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{1}, Sacrifice a Food: This creature gets +2/+2 until end of turn. Activate only once each turn."),
    )
    .with_adventure(
        CardDefinition::sorcery(HOLLOW_SCAVENGER_BAKERY_RAID, "Bakery Raid", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            ),
    )
}
