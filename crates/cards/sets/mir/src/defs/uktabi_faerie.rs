use crate::helpers::*;
use crate::ids::UKTABI_FAERIE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Uktabi Faerie: Flying
// {3}{G}, Sacrifice this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UKTABI_FAERIE, "Uktabi Faerie", "{1}{G}", &["Faerie"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{3}{G}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{3}{G}, Sacrifice this creature: Destroy target artifact."),
        )
}
