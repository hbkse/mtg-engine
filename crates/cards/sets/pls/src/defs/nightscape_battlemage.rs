use crate::ids::NIGHTSCAPE_BATTLEMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nightscape Battlemage: Kicker {2}{U} and/or {2}{R} (You may pay an additional {2}{U} and/or {2}{R} as you cast this spell.)
// When this creature enters, if it was kicked with its {2}{U} kicker, return up to two target nonblack creatures to their owners' hands.
// When this creature enters, if it was kicked with its {2}{R} kicker, destroy target land.
// Rule 702.33f: each "kicked with its [A] kicker" ability is linked to that kicker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIGHTSCAPE_BATTLEMAGE, "Nightscape Battlemage", "{2}{B}", &["Zombie", "Wizard"], 2, 2)
        .with_ability(Ability::kicker("{2}{U}"))
        .with_ability(Ability::kicker("{2}{R}"))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::KickedWith(0),
                vec![TargetSpec::object(ObjectFilter::creature().not_color(Color::Black))
                    .up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("When this creature enters, if it was kicked with its {2}{U} kicker, return up to two target nonblack creatures to their owners' hands."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::KickedWith(1),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, if it was kicked with its {2}{R} kicker, destroy target land."),
        )
}
