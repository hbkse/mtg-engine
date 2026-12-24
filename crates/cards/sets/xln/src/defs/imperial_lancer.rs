use crate::helpers::*;
use crate::ids::IMPERIAL_LANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Imperial Lancer: This creature has double strike as long as you control a Dinosaur.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPERIAL_LANCER,
        "Imperial Lancer",
        "{W}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
