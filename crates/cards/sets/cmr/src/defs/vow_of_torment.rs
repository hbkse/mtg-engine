use crate::helpers::*;
use crate::ids::VOW_OF_TORMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vow of Torment: Enchant creature
// Enchanted creature gets +2/+2, has menace, and can't attack you or planeswalkers you control. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        VOW_OF_TORMENT,
        "Vow of Torment",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Menace))
    // Rule 508.1c: "you" is this Aura's controller.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::cant_attack_player_or_planeswalkers(Who::You),
    }))
}
