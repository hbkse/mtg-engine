use crate::ids::OMNI_CHANGELING;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Omni-Changeling: Changeling (This card is every creature type.)
// Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// You may have this creature enter as a copy of any creature on the battlefield, except it has changeling.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OMNI_CHANGELING,
        "Omni-Changeling",
        "{3}{U}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_keywords(&[Changeling, Convoke])
    // Rule 707.9a: the exception is part of the copiable values, so the
    // copy is every creature type (702.73a).
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            add_abilities: vec![Ability::Keyword(Changeling)],
            ..Default::default()
        },
        then: None,
    }))
}
