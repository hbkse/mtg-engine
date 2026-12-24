use crate::helpers::*;
use crate::ids::VANGUARD_OF_THE_ROSE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Vanguard of the Rose: {1}, Sacrifice another creature or artifact: This creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VANGUARD_OF_THE_ROSE,
        "Vanguard of the Rose",
        "{1}{W}",
        &["Vampire", "Knight"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("{1}, Sacrifice another creature or artifact: This creature gains indestructible until end of turn. Tap it."),
    )
}
