use crate::helpers::*;
use crate::ids::CONGREGATION_GRYFF;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Congregation Gryff: Flying, lifelink
// Whenever this creature attacks while saddled, it gets +X/+X until end of turn, where X is the number of Mounts you control.
// Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    let mounts = || count(ObjectFilter::permanent().subtype("Mount").you_control());
    CardDefinition::creature(
        CONGREGATION_GRYFF,
        "Congregation Gryff",
        "{1}{G}{W}",
        &["Hippogriff", "Mount"],
        1,
        4,
    )
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: mounts(),
                toughness: mounts(),
            },
        )
        .with_text("Whenever this creature attacks while saddled, it gets +X/+X until end of turn, where X is the number of Mounts you control."),
    )
    .with_ability(Ability::saddle(3))
}
