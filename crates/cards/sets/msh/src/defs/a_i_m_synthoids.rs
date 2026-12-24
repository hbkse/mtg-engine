use crate::ids::A_I_M_SYNTHOIDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// A.I.M. Synthoids: When this creature enters, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        A_I_M_SYNTHOIDS,
        "A.I.M. Synthoids",
        "{2}",
        &["Robot", "Villain"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::surveil(2)).with_text("When this creature enters, surveil 2."),
    )
}
