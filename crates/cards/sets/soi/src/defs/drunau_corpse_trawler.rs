use crate::helpers::*;
use crate::ids::DRUNAU_CORPSE_TRAWLER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Drunau Corpse Trawler: When this creature enters, create a 2/2 black Zombie creature token.
// {2}{B}: Target Zombie gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUNAU_CORPSE_TRAWLER,
        "Drunau Corpse Trawler",
        "{3}{U}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("soi", token_ids::ZOMBIE_2_2_BLACK),
            1,
        ))
        .with_text("When this creature enters, create a 2/2 black Zombie creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Zombie"),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("{2}{B}: Target Zombie gains deathtouch until end of turn."),
    )
}
