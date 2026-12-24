use crate::helpers::*;
use crate::ids::GRUUL_NODOROG;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Gruul Nodorog: {R}: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUUL_NODOROG,
        "Gruul Nodorog",
        "{4}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Menace),
        )
        .with_text("{R}: This creature gains menace until end of turn. (It can't be blocked except by two or more creatures.)"),
    )
}
