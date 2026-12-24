use crate::helpers::*;
use crate::ids::PHYREXIAN_METAMORPH;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};

// Phyrexian Metamorph: ({U/P} can be paid with either {U} or 2 life.)
// You may have this creature enter as a copy of any artifact or creature on the battlefield, except it's an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_METAMORPH,
        "Phyrexian Metamorph",
        "{3}{U/P}",
        &["Phyrexian", "Shapeshifter"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: artifact_or_creature(),
        except: CopyExceptions {
            // Rule 707.9b: it's an artifact in addition to its other types.
            add_types: vec![CardType::Artifact],
            ..Default::default()
        },
        then: None,
    }))
}
