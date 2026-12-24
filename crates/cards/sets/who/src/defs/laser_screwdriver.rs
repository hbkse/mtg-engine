use crate::helpers::{ANY_COLOR, mana};
use crate::ids::LASER_SCREWDRIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Laser Screwdriver: {T}: Add one mana of any color.
// {1}, {T}: Tap target artifact.
// {2}, {T}: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// {3}, {T}: Goad target creature. (Until your next turn, it attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LASER_SCREWDRIVER, "Laser Screwdriver", "{3}")
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Tap target artifact."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::surveil(1))
                .with_text("{2}, {T}: Surveil 1."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::goad(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Goad target creature."),
        )
}
