use crate::helpers::*;
use crate::ids::AJANI_STRENGTH_OF_THE_PRIDE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ajani, Strength of the Pride: +1: You gain life equal to the number of creatures you control plus the number of planeswalkers you control.
// −2: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with "Whenever you gain life, put a +1/+1 counter on this token."
// 0: If you have at least 15 life more than your starting life total, exile Ajani and each artifact and creature your opponents control.
pub fn card() -> CardDefinition {
    // A creature planeswalker counts in both numbers: creatures minus
    // (−planeswalkers).
    let creatures_plus_planeswalkers = Amount::Minus(
        Box::new(count(creatures_you_control())),
        Box::new(Amount::Scaled(
            Box::new(count(planeswalkers_you_control())),
            -1,
        )),
    );
    CardDefinition::planeswalker(
        AJANI_STRENGTH_OF_THE_PRIDE,
        "Ajani, Strength of the Pride",
        "{2}{W}{W}",
        "Ajani",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: creatures_plus_planeswalkers,
            },
        )
        .with_text("+1: You gain life equal to the number of creatures you control plus the number of planeswalkers you control."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(token("m20", token_ids::AJANIS_PRIDEMATE), 1),
        )
        .with_text("−2: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with \"Whenever you gain life, put a +1/+1 counter on this token.\""),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::If {
                // Rule 103.4: the starting life total.
                condition: Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                        Box::new(Amount::StartingLife),
                    ),
                    n: 15,
                },
                // Ajani and the opponents' artifacts and creatures, exiled together.
                then: Box::new(Effect::exile(Objects::Matching(
                    ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::permanent().this(),
                        artifact_or_creature().opponent_controls(),
                    ]),
                ))),
                otherwise: None,
            },
        )
        .with_text("0: If you have at least 15 life more than your starting life total, exile Ajani and each artifact and creature your opponents control."),
    )
}
