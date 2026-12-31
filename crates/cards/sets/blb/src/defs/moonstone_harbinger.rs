use crate::ids::MOONSTONE_HARBINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Moonstone Harbinger: Flying, deathtouch
// Whenever you gain or lose life during your turn, Bats you control get +1/+0 and gain deathtouch until end of turn. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let bats = || Objects::Matching(ObjectFilter::permanent().subtype("Bat").you_control());
    CardDefinition::creature(
        MOONSTONE_HARBINGER,
        "Moonstone Harbinger",
        "{2}{B}",
        &["Bat", "Warrior"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::While {
                trigger: Box::new(Trigger::AnyOf(vec![
                    Trigger::gains_life(Who::You, false),
                    Trigger::loses_life(Who::You),
                ])),
                condition: Condition::YourTurn,
            },
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: bats(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(bats(), Keyword::Deathtouch),
            ]),
        )
        .with_text("Whenever you gain or lose life during your turn, Bats you control get +1/+0 and gain deathtouch until end of turn. This ability triggers only once each turn."),
    )
}
