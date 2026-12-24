use crate::helpers::*;
use crate::ids::PTERODON_KNIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Pterodon Knight: This creature has flying as long as you control a Dinosaur.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PTERODON_KNIGHT,
        "Pterodon Knight",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_ability(self_static(
        you_control_one(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
