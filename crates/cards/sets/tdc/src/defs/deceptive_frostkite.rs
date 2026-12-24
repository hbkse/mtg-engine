use crate::helpers::*;
use crate::ids::DECEPTIVE_FROSTKITE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Deceptive Frostkite: Flying
// You may have this creature enter as a copy of a creature you control with power 4 or greater, except it's a Dragon in addition to its other types and it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DECEPTIVE_FROSTKITE,
        "Deceptive Frostkite",
        "{U}{U}",
        &["Dragon"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: creatures_you_control().min_power(4),
        except: CopyExceptions {
            add_subtypes: strings(&["Dragon"]),
            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
            ..Default::default()
        },
        then: None,
    }))
}
