use crate::helpers::*;
use crate::ids::JOSU_VESS_LICH_KNIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Josu Vess, Lich Knight: Kicker {5}{B} (You may pay an additional {5}{B} as you cast this spell.)
// Menace
// When Josu Vess enters, if he was kicked, create eight 2/2 black Zombie Knight creature tokens with menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOSU_VESS_LICH_KNIGHT,
        "Josu Vess, Lich Knight",
        "{2}{B}{B}",
        &["Zombie", "Knight"],
        4,
        5,
    )
    .legendary()
    .with_ability(Ability::kicker("{5}{B}"))
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::create_tokens(token("dom", token_ids::ZOMBIE_KNIGHT), 8),
        )
        .with_text("When Josu Vess enters, if he was kicked, create eight 2/2 black Zombie Knight creature tokens with menace."),
    )
}
