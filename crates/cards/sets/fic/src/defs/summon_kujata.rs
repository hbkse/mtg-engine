use crate::helpers::*;
use crate::ids::SUMMON_KUJATA;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Summon: Kujata: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Lightning — This creature deals 3 damage to each of up to two target creatures.
// II — Ice — Up to three target creatures can't block this turn.
// III — Fire — Discard a card, then draw two cards. When you discard a card this way, this creature deals damage equal to that card's mana value to each opponent.
// Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_KUJATA, "Summon: Kujata", "{5}{R}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Ox"])
        .with_pt(7, 5)
        .with_keywords(&[Trample, Haste])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("I — Lightning — This creature deals 3 damage to each of up to two target creatures."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
                Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
            )
            .with_text("II — Ice — Up to three target creatures can't block this turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    discard(1).named("discarded"),
                    // Rule 603.12: "when you discard a card this way".
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("discarded"),
                            n: 1,
                        },
                        Effect::seq(vec![
                            Effect::SetX(Amount::Aggregate {
                                over: Objects::named("discarded"),
                                what: Aggregate::TotalManaValue,
                            }),
                            Effect::ReflexiveTrigger {
                                targets: vec![],
                                effect: Box::new(Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Players(PlayerRef::EachOpponent),
                                    amount: Amount::X,
                                }),
                            },
                        ]),
                    ),
                    Effect::draw(2),
                ]),
            )
            .with_text("III — Fire — Discard a card, then draw two cards. When you discard a card this way, this creature deals damage equal to that card's mana value to each opponent."),
        )
}
