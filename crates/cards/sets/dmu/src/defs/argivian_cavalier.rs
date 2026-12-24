use crate::helpers::*;
use crate::ids::ARGIVIAN_CAVALIER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Argivian Cavalier: Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
// When this creature enters, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGIVIAN_CAVALIER,
        "Argivian Cavalier",
        "{2}{W}",
        &["Orc", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::enlist())
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("dmu", token_ids::SOLDIER_1_1_WHITE),
            1,
        ))
        .with_text("When this creature enters, create a 1/1 white Soldier creature token."),
    )
}
