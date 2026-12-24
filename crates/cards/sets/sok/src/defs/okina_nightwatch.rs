use crate::helpers::*;
use crate::ids::OKINA_NIGHTWATCH;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Okina Nightwatch: As long as you have more cards in hand than each opponent, this creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OKINA_NIGHTWATCH,
        "Okina Nightwatch",
        "{4}{G}",
        &["Human", "Monk"],
        4,
        3,
    )
    .with_ability(self_static(
        more_cards_in_hand(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        },
    ))
}
