use crate::ids::QUICKSILVER_GARGANTUAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Quicksilver Gargantuan: You may have this creature enter as a copy of any creature on the battlefield, except it's 7/7.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKSILVER_GARGANTUAN,
        "Quicksilver Gargantuan",
        "{5}{U}{U}",
        &["Shapeshifter"],
        7,
        7,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions {
            power_toughness: Some((7, 7)),
            ..Default::default()
        },
        then: None,
    }))
}
