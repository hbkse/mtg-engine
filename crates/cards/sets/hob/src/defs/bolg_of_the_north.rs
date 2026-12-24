use crate::ids::BOLG_OF_THE_NORTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bolg of the North: When Bolg enters, you may sacrifice another creature. When you do, Bolg deals damage equal to that creature's power to another target creature. If excess damage was dealt this way, amass Goblins X, where X is that excess damage. (Put X +1/+1 counters on an Army you control. It's also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLG_OF_THE_NORTH,
        "Bolg of the North",
        "{3}{B}{R}",
        &["Goblin", "Soldier"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::creature().you_control().other(),
            },
            // Rule 603.12: a reflexive trigger.
            then: Some(Box::new(Effect::seq(vec![
                Effect::SetX(Amount::Quantity {
                    of: Objects::named("paid"),
                    what: Quantity::Power,
                }),
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::creature().other())],
                    effect: Box::new(Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }.named("damaged"),
                        // Rule 120.4b: the excess damage.
                        Effect::SetX(Amount::excess_named("damaged")),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::X,
                                n: 1,
                            },
                            Effect::amass(PlayerRef::Controller, "Goblin", Amount::X),
                        ),
                    ])),
                },
            ]))),
            otherwise: None,
        })
        .with_text("When Bolg enters, you may sacrifice another creature. When you do, Bolg deals damage equal to that creature's power to another target creature. If excess damage was dealt this way, amass Goblins X, where X is that excess damage."),
    )
}
