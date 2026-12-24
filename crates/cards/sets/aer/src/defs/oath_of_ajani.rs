use crate::helpers::*;
use crate::ids::OATH_OF_AJANI;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Oath of Ajani: When Oath of Ajani enters, put a +1/+1 counter on each creature you control.
// Planeswalker spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OATH_OF_AJANI, "Oath of Ajani", "{G}{W}")
        .legendary()
        .with_ability(
            mtg_engine_core::ability::Ability::when_enters(plus_one_counter_on(Objects::Matching(
                creatures_you_control(),
            )))
            .with_text(
                "When Oath of Ajani enters, put a +1/+1 counter on each creature you control.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(CardType::Planeswalker),
            amount: 1,
            per: None,
        }))
}
