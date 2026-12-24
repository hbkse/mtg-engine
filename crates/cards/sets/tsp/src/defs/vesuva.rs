use crate::ids::VESUVA;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Vesuva: You may have this land enter tapped as a copy of any land on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::land(VESUVA, "Vesuva").with_ability(Ability::Static(
        StaticAbility::EntersAsCopy {
            of: ObjectFilter::permanent().with_type(CardType::Land),
            // Rules 614.1c / 707.9e: it enters tapped only if it copies something.
            except: CopyExceptions {
                enters_tapped: true,
                ..Default::default()
            },
            then: None,
        },
    ))
}
