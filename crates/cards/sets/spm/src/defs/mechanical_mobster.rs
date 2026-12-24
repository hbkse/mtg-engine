use crate::helpers::*;
use crate::ids::MECHANICAL_MOBSTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mechanical Mobster: When this creature enters, exile up to one target card from a graveyard. Target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MECHANICAL_MOBSTER,
        "Mechanical Mobster",
        "{3}",
        &["Human", "Robot", "Villain"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(creatures_you_control()),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::connive_objects(Objects::Target(1)),
            ]),
        )
        .with_text("When this creature enters, exile up to one target card from a graveyard. Target creature you control connives."),
    )
}
