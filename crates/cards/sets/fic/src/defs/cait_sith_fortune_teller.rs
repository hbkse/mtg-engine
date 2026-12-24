use crate::ids::CAIT_SITH_FORTUNE_TELLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Cait Sith, Fortune Teller: Lucky Slots — At the beginning of combat on your turn, scry 1, then exile the top card of your library. You may play that card this turn. When you exile a card this way, target creature you control gets +X/+0 until end of turn, where X is that card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAIT_SITH_FORTUNE_TELLER,
        "Cait Sith, Fortune Teller",
        "{3}{R}",
        &["Cat", "Moogle"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::scry(1),
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
                // Rule 603.12: "when you exile a card this way".
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    Effect::seq(vec![
                        // The exiled card's mana value, even if it's cast in
                        // response to the reflexive trigger.
                        Effect::SetX(Amount::Aggregate {
                            over: Objects::named("exiled"),
                            what: Aggregate::TotalManaValue,
                        }),
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().you_control()],
                            effect: Box::new(Effect::Pump {
                                what: Objects::Target(0),
                                power: Amount::X,
                                toughness: Amount::Fixed(0),
                            }),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("Lucky Slots — At the beginning of combat on your turn, scry 1, then exile the top card of your library. You may play that card this turn. When you exile a card this way, target creature you control gets +X/+0 until end of turn, where X is that card's mana value."),
    )
}
