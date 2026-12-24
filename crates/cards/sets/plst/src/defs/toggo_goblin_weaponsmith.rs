use crate::helpers::*;
use crate::ids::TOGGO_GOBLIN_WEAPONSMITH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Toggo, Goblin Weaponsmith: Landfall — Whenever a land you control enters, create a colorless Equipment artifact token named Rock with "Equipped creature has '{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target'" and equip {1}.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOGGO_GOBLIN_WEAPONSMITH,
        "Toggo, Goblin Weaponsmith",
        "{2}{R}",
        &["Goblin", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[mtg_engine_core::ability::Keyword::Partner])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::create_tokens(token("cmr", token_ids::ROCK), 1),
        )
        .with_text("Landfall — Whenever a land you control enters, create a colorless Equipment artifact token named Rock with \"Equipped creature has '{1}, {T}, Sacrifice Rock: This creature deals 2 damage to any target'\" and equip {1}."),
    )
}
