use crate::helpers::*;
use crate::ids::ICHORMOON_GAUNTLET;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ichormoon Gauntlet: Planeswalkers you control have "[0]: Proliferate" and "[−12]: Take an extra turn after this one."
// Whenever you cast a noncreature spell, choose a counter on target permanent. Put an additional counter of that kind on that permanent.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ICHORMOON_GAUNTLET, "Ichormoon Gauntlet", "{2}{U}")
        .with_ability(planeswalkers_have(
            Ability::loyalty(0, vec![], Effect::Proliferate).with_text("0: Proliferate"),
        ))
        .with_ability(planeswalkers_have(
            Ability::loyalty(
                -12,
                vec![],
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
            .with_text("−12: Take an extra turn after this one."),
        ))
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell()),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::another_counter_of_chosen_kind(0),
            )
            .with_text("Whenever you cast a noncreature spell, choose a counter on target permanent. Put an additional counter of that kind on that permanent."),
        )
}
