use crate::helpers::*;
use crate::ids::KELDON_NECROPOLIS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;

// Keldon Necropolis: {T}: Add {C}.
// {4}{R}, {T}, Sacrifice a creature: Keldon Necropolis deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::land(KELDON_NECROPOLIS, "Keldon Necropolis")
        .legendary()
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{4}{R}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{4}{R}, {T}, Sacrifice a creature: Keldon Necropolis deals 2 damage to any target."),
        )
}
