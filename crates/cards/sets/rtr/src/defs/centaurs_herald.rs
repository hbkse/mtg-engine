use crate::helpers::*;
use crate::ids::CENTAURS_HERALD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Centaur's Herald: {2}{G}, Sacrifice this creature: Create a 3/3 green Centaur creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CENTAURS_HERALD,
        "Centaur's Herald",
        "{G}",
        &["Elf", "Scout"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::create_tokens(token("rtr", token_ids::CENTAUR_3_3_GREEN), 1),
        )
        .with_text("{2}{G}, Sacrifice this creature: Create a 3/3 green Centaur creature token."),
    )
}
