use crate::helpers::*;
use crate::ids::SYNTH_INFILTRATOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Synth Infiltrator: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// You may have this creature enter as a copy of any creature on the battlefield, except it's a Synth artifact creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYNTH_INFILTRATOR,
        "Synth Infiltrator",
        "{3}{U}{U}",
        &["Synth"],
        0,
        0,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::improvise())
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_types: vec![CardType::Artifact, CardType::Creature],
            add_subtypes: strings(&["Synth"]),
            ..Default::default()
        },
        then: None,
    }))
}
