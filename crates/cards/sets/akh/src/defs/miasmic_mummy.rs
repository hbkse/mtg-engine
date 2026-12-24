use crate::helpers::*;
use crate::ids::MIASMIC_MUMMY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Miasmic Mummy: When this creature enters, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIASMIC_MUMMY,
        "Miasmic Mummy",
        "{1}{B}",
        &["Zombie", "Jackal"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            discard_for(1, PlayerRef::EachPlayer),
        )
        .with_text("When this creature enters, each player discards a card."),
    )
}
