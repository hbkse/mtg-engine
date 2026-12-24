use crate::helpers::*;
use crate::ids::SOULCATCHERS_AERIE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Soulcatchers' Aerie: Whenever a Bird is put into your graveyard from the battlefield, put a feather counter on this enchantment.
// Bird creatures get +1/+1 for each feather counter on this enchantment.
pub fn card() -> CardDefinition {
    let feathers = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("feather")),
    };
    CardDefinition::enchantment(SOULCATCHERS_AERIE, "Soulcatchers' Aerie", "{1}{W}")
    .with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::permanent().subtype("Bird").you_own(), FilterZone::Battlefield), vec![], put_counters(Objects::This, named("feather"), 1)).with_text("Whenever a Bird is put into your graveyard from the battlefield, put a feather counter on this enchantment."))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness { filter: ObjectFilter::creature().subtype("Bird"), power: feathers(), toughness: feathers() }))
}
