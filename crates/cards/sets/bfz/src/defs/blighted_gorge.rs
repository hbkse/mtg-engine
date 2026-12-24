use crate::helpers::*;
use crate::ids::BLIGHTED_GORGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::TargetSpec;

// Blighted Gorge: {T}: Add {C}.
// {4}{R}, {T}, Sacrifice this land: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::land(BLIGHTED_GORGE, "Blighted Gorge")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{4}{R}, {T}, Sacrifice this land: It deals 2 damage to any target."),
        )
}
