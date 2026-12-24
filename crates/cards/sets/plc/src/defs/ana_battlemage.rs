use crate::ids::ANA_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ana Battlemage: Kicker {2}{U} and/or {1}{B} (You may pay an additional {2}{U} and/or {1}{B} as you cast this spell.)
// When this creature enters, if it was kicked with its {2}{U} kicker, target player discards three cards.
// When this creature enters, if it was kicked with its {1}{B} kicker, tap target untapped creature and that creature deals damage equal to its power to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANA_BATTLEMAGE,
        "Ana Battlemage",
        "{2}{G}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::kicker("{2}{U}"))
    .with_ability(Ability::kicker("{1}{B}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::KickedWith(0),
            vec![TargetSpec::player()],
            Effect::Discard {
                player: PlayerRef::Target(0),
                count: Some(Amount::Fixed(3)),
            },
        )
        .with_text("When this creature enters, if it was kicked with its {2}{U} kicker, target player discards three cards."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::KickedWith(1),
            vec![TargetSpec::object(
                ObjectFilter::creature().tapped(false),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, if it was kicked with its {1}{B} kicker, tap target untapped creature and that creature deals damage equal to its power to its controller."),
    )
}
