use crate::helpers::*;
use crate::ids::THORN_THRASH_VIASHINO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thorn-Thrash Viashino: Devour 2 (As this creature enters, you may sacrifice any number of creatures. It enters with twice that many +1/+1 counters on it.)
// {G}: This creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORN_THRASH_VIASHINO,
        "Thorn-Thrash Viashino",
        "{3}{R}",
        &["Lizard", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::devour(2))
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        )
        .with_text("{G}: This creature gains trample until end of turn."),
    )
}
