use crate::helpers::*;
use crate::ids::MARSHAL_OF_THE_LOST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Marshal of the Lost: Deathtouch
// Whenever you attack, target creature gets +X/+X until end of turn, where X is the number of attacking creatures.
pub fn card() -> CardDefinition {
    let x = count(ObjectFilter::creature().attacking());
    CardDefinition::creature(
        MARSHAL_OF_THE_LOST,
        "Marshal of the Lost",
        "{2}{W}{B}",
        &["Orc", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: x.clone(),
                toughness: x,
            },
        )
        .with_text("Whenever you attack, target creature gets +X/+X until end of turn, where X is the number of attacking creatures."),
    )
}
