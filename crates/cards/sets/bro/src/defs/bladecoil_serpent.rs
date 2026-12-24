use crate::ids::BLADECOIL_SERPENT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaType;

// Bladecoil Serpent: When this creature enters, for each {U}{U} spent to cast it, draw a card.
// When this creature enters, for each {B}{B} spent to cast it, each opponent discards a card.
// When this creature enters, for each {R}{R} spent to cast it, it gets +1/+0 and gains trample and haste until end of turn.
pub fn card() -> CardDefinition {
    // Rule 601.2h: the mana spent to cast it; each pair is one.
    let pairs = |kind: ManaType| Amount::DividedBy {
        of: Box::new(Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        }),
        divisor: 2,
        round_up: false,
    };
    CardDefinition::creature(
        BLADECOIL_SERPENT,
        "Bladecoil Serpent",
        "{X}{6}",
        &["Serpent"],
        5,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: pairs(ManaType::Blue),
            },
        )
        .with_text("When this creature enters, for each {U}{U} spent to cast it, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Discard {
                player: PlayerRef::EachOpponent,
                count: Some(pairs(ManaType::Black)),
            },
        )
        .with_text(
            "When this creature enters, for each {B}{B} spent to cast it, each opponent discards a card.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: pairs(ManaType::Red),
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::This,
                        power: pairs(ManaType::Red),
                        toughness: Amount::Fixed(0),
                    },
                    Effect::gain_keyword(Objects::This, Trample),
                    Effect::gain_keyword(Objects::This, Haste),
                ]),
            ),
        )
        .with_text("When this creature enters, for each {R}{R} spent to cast it, it gets +1/+0 and gains trample and haste until end of turn."),
    )
}
