use crate::helpers::*;
use crate::ids::MALLEABLE_IMPOSTOR;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Malleable Impostor: Flash
// Flying
// You may have this creature enter as a copy of a creature an opponent controls, except it's a Faerie Shapeshifter in addition to its other types and it has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALLEABLE_IMPOSTOR,
        "Malleable Impostor",
        "{3}{U}",
        &["Faerie", "Shapeshifter"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: opponents_creatures(),
        except: CopyExceptions {
            add_subtypes: strings(&["Faerie", "Shapeshifter"]),
            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
            ..Default::default()
        },
        then: None,
    }))
}
