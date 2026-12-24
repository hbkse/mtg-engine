use crate::helpers::*;
use crate::ids::ELAS_IL_KOR_SADISTIC_PILGRIM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Elas il-Kor, Sadistic Pilgrim: Deathtouch
// Whenever another creature you control enters, you gain 1 life.
// Whenever another creature you control dies, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELAS_IL_KOR_SADISTIC_PILGRIM,
        "Elas il-Kor, Sadistic Pilgrim",
        "{W}{B}",
        &["Phyrexian", "Kor", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
            .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever another creature you control dies, each opponent loses 1 life."),
    )
}
