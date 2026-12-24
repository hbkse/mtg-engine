use crate::helpers::*;
use crate::ids::ZAR_OJANEN_SCION_OF_EFRAVA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zar Ojanen, Scion of Efrava: Domain — Whenever Zar Ojanen becomes tapped, put a +1/+1 counter on each creature you control with toughness less than the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAR_OJANEN_SCION_OF_EFRAVA,
        "Zar Ojanen, Scion of Efrava",
        "{3}{G}{W}",
        &["Cat", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            plus_one_counter_on(Objects::Matching(
                creatures_you_control().max_toughness_amount(Amount::Plus(Box::new(domain()), -1)),
            )),
        )
        .with_text("Domain — Whenever Zar Ojanen becomes tapped, put a +1/+1 counter on each creature you control with toughness less than the number of basic land types among lands you control."),
    )
}
