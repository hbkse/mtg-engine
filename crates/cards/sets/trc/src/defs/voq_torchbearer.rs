use crate::ids::VOQ_TORCHBEARER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Voq, Torchbearer: Menace
// ChoH'a' — You may have Voq enter as a copy of a creature card in a graveyard, except he's a Klingon Spy in addition to his other types and has menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOQ_TORCHBEARER,
        "Voq, Torchbearer",
        "{3}{B}",
        &["Klingon", "Spy"],
        4,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    // Rules 707.9a-b: the exceptions are part of the copy.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        except: CopyExceptions {
            add_subtypes: vec!["Klingon".into(), "Spy".into()],
            add_abilities: vec![Ability::Keyword(Keyword::Menace)],
            ..Default::default()
        },
        then: None,
    }))
}
