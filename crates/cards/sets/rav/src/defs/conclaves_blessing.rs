use crate::helpers::*;
use crate::ids::CONCLAVES_BLESSING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Conclave's Blessing: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Enchant creature
// Enchanted creature gets +0/+2 for each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CONCLAVES_BLESSING,
        "Conclave's Blessing",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Fixed(0),
        // "Other" than the enchanted creature itself.
        toughness: Amount::Scaled(
            Box::new(count(
                creatures_you_control().except(ObjectFilter::attached()),
            )),
            2,
        ),
    }))
}
