use crate::helpers::*;
use crate::ids::OGRE_JAILBREAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Ogre Jailbreaker: Defender
// This creature can attack as though it didn't have defender as long as you control a Gate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OGRE_JAILBREAKER,
        "Ogre Jailbreaker",
        "{3}{B}",
        &["Ogre", "Rogue"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().you_control().subtype("Gate"), 1),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
