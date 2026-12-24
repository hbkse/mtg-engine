use crate::helpers::*;
use crate::ids::GALACTUS_DEVOURER_OF_WORLDS;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Galactus, Devourer of Worlds: Flying, trample, indestructible
// When Galactus enters, exile target permanent.
// Insatiable Hunger — Galactus attacks an opponent with the most life among your opponents each combat if able unless you control a creature named Silver Surfer, Galactus's Herald.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALACTUS_DEVOURER_OF_WORLDS,
        "Galactus, Devourer of Worlds",
        "{10}",
        &["Elder", "Alien"],
        12,
        12,
    )
    .legendary()
    .with_keywords(&[Flying, Trample, Indestructible])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When Galactus enters, exile target permanent."),
    )
    // Insatiable Hunger. Rule 508.1d: a requirement to attack that player,
    // not a planeswalker they control. With two players your one opponent
    // is the opponent with the most life among your opponents.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_one(
            creatures_you_control().named("Silver Surfer, Galactus's Herald"),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksPlayerIfAble(Who::Opponent),
        },
    ))
}
