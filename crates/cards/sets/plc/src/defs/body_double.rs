use crate::ids::BODY_DOUBLE;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Body Double: You may have this creature enter as a copy of any creature card in a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BODY_DOUBLE,
        "Body Double",
        "{4}{U}",
        &["Shapeshifter"],
        0,
        0,
    )
    // Rule 707.5 / 614.1c: a replacement effect as it enters.
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        except: CopyExceptions::default(),
        then: None,
    }))
}
