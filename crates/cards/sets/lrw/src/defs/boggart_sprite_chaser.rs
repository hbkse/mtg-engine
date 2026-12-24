use crate::helpers::*;
use crate::ids::BOGGART_SPRITE_CHASER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boggart Sprite-Chaser: As long as you control a Faerie, this creature gets +1/+1 and has flying.
pub fn card() -> CardDefinition {
    let faerie = || you_control_one(ObjectFilter::permanent().subtype("Faerie"));
    CardDefinition::creature(
        BOGGART_SPRITE_CHASER,
        "Boggart Sprite-Chaser",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        2,
    )
    .with_ability(self_static(
        faerie(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        faerie(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
