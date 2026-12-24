use crate::ids::PYROCLASTIC_HELLION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Pyroclastic Hellion: When this creature enters, you may return a land you control to its owner's hand. When you do, this creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PYROCLASTIC_HELLION,
        "Pyroclastic Hellion",
        "{4}{R}",
        &["Hellion"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::permanent().with_type(CardType::Land).you_control(),
                    1,
                ).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("returned"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachOpponent),
                            amount: Amount::Fixed(2),
                        }),
                    },
                ),
            ])),
        })
        .with_text("When this creature enters, you may return a land you control to its owner's hand. When you do, this creature deals 2 damage to each opponent."),
    )
}
