use crate::helpers::*;
use crate::ids::SPELLSKITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Spellskite: {U/P}: Change a target of target spell or ability to this creature. ({U/P} can be paid with either {U} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPELLSKITE, "Spellskite", "{2}", &["Phyrexian", "Horror"], 0, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{U/P}")],
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::Object(ObjectFilter::spell()),
                    TargetFilter::stack_ability(ControllerFilter::Any),
                ]))],
                Effect::ChangeATargetTo {
                    target: Objects::Target(0),
                    to: Objects::This,
                },
            )
            .with_text("{U/P}: Change a target of target spell or ability to this creature. ({U/P} can be paid with either {U} or 2 life.)"),
        )
}
