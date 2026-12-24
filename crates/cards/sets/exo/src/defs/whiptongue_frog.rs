use crate::helpers::*;
use crate::ids::WHIPTONGUE_FROG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Whiptongue Frog: {U}: This creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WHIPTONGUE_FROG,
        "Whiptongue Frog",
        "{2}{U}",
        &["Frog"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("{U}: This creature gains flying until end of turn."),
    )
}
