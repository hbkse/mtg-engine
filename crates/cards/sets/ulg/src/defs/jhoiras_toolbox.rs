use crate::helpers::*;
use crate::ids::JHOIRAS_TOOLBOX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Jhoira's Toolbox: {2}: Regenerate target artifact creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JHOIRAS_TOOLBOX,
        "Jhoira's Toolbox",
        "{2}",
        &["Insect"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{2}: Regenerate target artifact creature."),
    )
}
