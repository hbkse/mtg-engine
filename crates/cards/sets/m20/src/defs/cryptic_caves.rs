use crate::helpers::*;
use crate::ids::CRYPTIC_CAVES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::ObjectFilter;

// Cryptic Caves: {T}: Add {C}. {1}, {T}, Sacrifice this land: Draw a card. Activate only if you control five or more lands.
pub fn card() -> CardDefinition {
    CardDefinition::land(CRYPTIC_CAVES, "Cryptic Caves")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
            false,
            false,
            Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().with_type(Land).you_control(),
                    ),
                    what: Aggregate::Count,
                },
                n: 5,
            }),
        ).with_text("{1}, {T}, Sacrifice this land: Draw a card. Activate only if you control five or more lands."))
}
