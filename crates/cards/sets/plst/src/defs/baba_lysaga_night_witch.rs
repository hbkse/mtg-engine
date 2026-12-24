use crate::helpers::*;
use crate::ids::BABA_LYSAGA_NIGHT_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Baba Lysaga, Night Witch: {T}, Sacrifice up to three permanents: If there were three or more card types among the sacrificed permanents, each opponent loses 3 life, you gain 3 life, and you draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BABA_LYSAGA_NIGHT_WITCH, "Baba Lysaga, Night Witch", "{1}{B}{G}", &["Human", "Warlock"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![
                    Cost::Tap,
                    Cost::SacrificeAnyNumber {
                        filter: ObjectFilter::permanent().you_control(),
                        min: Amount::Fixed(0),
                        together: vec![Together::AtMost(Amount::Fixed(3))],
                    },
                ],
                vec![],
                Effect::when(
                    Condition::AmountAtLeast {
                        // Rule 608.2h: each as it last existed.
                        amount: Amount::Aggregate {
                            over: Objects::PermanentsPaidForCost,
                            what: Aggregate::DistinctCardTypes,
                        },
                        n: 3,
                    },
                    Effect::seq(vec![
                        lose(3, PlayerRef::EachOpponent),
                        Effect::gain_life(3),
                        Effect::draw(3),
                    ]),
                ),
            )
            .with_text("{T}, Sacrifice up to three permanents: If there were three or more card types among the sacrificed permanents, each opponent loses 3 life, you gain 3 life, and you draw three cards."),
        )
}
