use crate::helpers::*;
use crate::ids::USHER_OF_THE_FALLEN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Usher of the Fallen: Boast — {1}{W}: Create a 1/1 white Human Warrior creature token. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        USHER_OF_THE_FALLEN,
        "Usher of the Fallen",
        "{W}",
        &["Spirit", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}{W}")],
            vec![],
            Effect::create_tokens(token("khm", token_ids::HUMAN_WARRIOR_1_1_WHITE), 1),
        )
        .with_text("Boast — {1}{W}: Create a 1/1 white Human Warrior creature token."),
    )
}
