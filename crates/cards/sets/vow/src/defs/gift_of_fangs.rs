use crate::ids::GIFT_OF_FANGS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Gift of Fangs: Enchant creature
// Enchanted creature gets +2/+2 as long as it's a Vampire. Otherwise, it gets -2/-2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_FANGS,
        "Gift of Fangs",
        "{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached().subtype("Vampire"),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached().not_subtype("Vampire"),
        power: Amount::Fixed(-2),
        toughness: Amount::Fixed(-2),
    }))
}
