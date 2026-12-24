use crate::helpers::*;
use crate::ids::THE_HOWLING_ABOMINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// The Howling Abomination: Haste
// The Howling Abomination has trample as long as you've cast three or more spells this turn.
// Whenever The Howling Abomination becomes the target of a spell, it gets +2/+2 until end of turn and deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_HOWLING_ABOMINATION, "The Howling Abomination", "{3}{R}{G}", &["Human", "Beast", "Warrior"], 5, 5)
        .legendary()
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::CountEvents {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                    window: Window::ThisTurn,
                },
                n: 3,
            },
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Trample)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .by(Who::Any)
                        .with(EventPredicate::TargetedByAbility(false)),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachOpponent),
                        amount: Amount::Fixed(2),
                    },
                ]),
            )
            .with_text("Whenever The Howling Abomination becomes the target of a spell, it gets +2/+2 until end of turn and deals 2 damage to each opponent."),
        )
}
