use crate::ids::ATOGATOG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Atogatog: Sacrifice an Atog creature: Atogatog gets +X/+X until end of turn, where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::PaidForCost,
        what: Quantity::Power,
    };
    CardDefinition::creature(ATOGATOG, "Atogatog", "{W}{U}{B}{R}{G}", &["Atog"], 5, 5)
    .legendary()
    .with_ability(Ability::activated(vec![Cost::SacrificeMatching(ObjectFilter::creature().subtype("Atog"))], vec![], Effect::Pump { what: Objects::This, power: x(), toughness: x() }).with_text("Sacrifice an Atog creature: Atogatog gets +X/+X until end of turn, where X is the sacrificed creature's power."))
}
