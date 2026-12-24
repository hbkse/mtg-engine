use crate::helpers::*;
use crate::ids::ELLIE_VENGEFUL_HUNTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ellie, Vengeful Hunter: Pay 2 life, Sacrifice another creature: Ellie deals 2 damage to target player and gains indestructible until end of turn.
// Partner—Survivors (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELLIE_VENGEFUL_HUNTER, "Ellie, Vengeful Hunter", "{1}{B}{R}", &["Human", "Survivor"], 3, 1)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            Ability::activated(
                vec![Cost::PayLife(2), Cost::SacrificeMatching(creatures_you_control().other())],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::damage(2, DamageTo::Target(0)),
                    Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                ]),
            )
            .with_text("Pay 2 life, Sacrifice another creature: Ellie deals 2 damage to target player and gains indestructible until end of turn."),
        )
}
