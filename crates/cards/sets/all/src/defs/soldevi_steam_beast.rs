use crate::helpers::*;
use crate::ids::SOLDEVI_STEAM_BEAST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soldevi Steam Beast: Whenever this creature becomes tapped, target opponent gains 2 life.
// {2}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDEVI_STEAM_BEAST,
        "Soldevi Steam Beast",
        "{5}",
        &["Beast"],
        4,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::opponent()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("Whenever this creature becomes tapped, target opponent gains 2 life."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{2}: Regenerate this creature."),
    )
}
