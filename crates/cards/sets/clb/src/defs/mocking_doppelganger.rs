use crate::helpers::*;
use crate::ids::MOCKING_DOPPELGANGER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Mocking Doppelganger: Flash
// You may have this creature enter as a copy of a creature an opponent controls, except it has "Other creatures with the same name as this creature are goaded." (They attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOCKING_DOPPELGANGER,
        "Mocking Doppelganger",
        "{3}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: opponents_creatures(),
        except: CopyExceptions {
            add_abilities: vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature()
                    .other()
                    .shares(SharedQuality::Name, ObjectFilter::attached_self()),
                restriction: Restriction::Goaded,
            })],
            ..Default::default()
        },
        then: None,
    }))
}
