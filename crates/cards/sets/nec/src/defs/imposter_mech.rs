use crate::helpers::*;
use crate::ids::IMPOSTER_MECH;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Imposter Mech: You may have this Vehicle enter as a copy of a creature an opponent controls, except it's a Vehicle artifact with crew 3 and it loses all other card types.
// Crew 3
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPOSTER_MECH, "Imposter Mech", "{1}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 1)
        // Rules 614.1c, 707.9b, 205.1a: the only card type is artifact, and
        // the subtypes that went with the others go too (205.3d).
        .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
            of: ObjectFilter::creature().opponent_controls(),
            except: CopyExceptions {
                set_types: Some(vec![CardType::Artifact]),
                set_subtypes: Some(strings(&["Vehicle"])),
                add_abilities: vec![Ability::crew(3)],
                ..Default::default()
            },
            then: None,
        }))
        .with_ability(Ability::crew(3))
}
