use crate::helpers::*;
use crate::ids::DWARVEN_CASTLE_GUARD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dwarven Castle Guard: When this creature dies, create a 1/1 colorless Hero creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_CASTLE_GUARD,
        "Dwarven Castle Guard",
        "{1}{W}",
        &["Dwarf", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("fin", token_ids::HERO_1_1_COLORLESS),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 colorless Hero creature token."),
    )
}
