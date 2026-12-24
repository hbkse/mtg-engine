use crate::helpers::*;
use crate::ids::FALCON_WINGED_WONDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Falcon, Winged Wonder: Flying
// Avian Telepathy — When Falcon enters, create Redwing, a legendary 1/1 blue Bird Scout creature token with flying and "Whenever Redwing attacks, surveil 1." (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FALCON_WINGED_WONDER,
        "Falcon, Winged Wonder",
        "{4}{U}",
        &["Human", "Hero"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("msh", token_ids::REDWING), 1))
            .with_text("Avian Telepathy — When Falcon enters, create Redwing, a legendary 1/1 blue Bird Scout creature token with flying and \"Whenever Redwing attacks, surveil 1.\""),
    )
}
