use crate::ids::WICKED_GUARDIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wicked Guardian: When this creature enters, you may have it deal 2 damage to another creature you control. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WICKED_GUARDIAN,
        "Wicked Guardian",
        "{3}{B}",
        &["Human", "Noble"],
        4,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::creature().you_control().other(),
                    1,
                ).named("chosen"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("chosen"),
                        filter: ObjectFilter::in_zone(FilterZone::Any),
                    },
                    Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Each(ObjectFilter::creature().among(Objects::named("chosen"))),
                            amount: Amount::Fixed(2),
                        },
                        Effect::draw(1),
                    ]),
                ),
            ])),
        })
        .with_text("When this creature enters, you may have it deal 2 damage to another creature you control. If you do, draw a card."),
    )
}
