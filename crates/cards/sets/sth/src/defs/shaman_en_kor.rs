use crate::helpers::*;
use crate::ids::SHAMAN_EN_KOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Shaman en-Kor: {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.
// {1}{W}: The next time a source of your choice would deal damage to target creature this turn, that damage is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMAN_EN_KOR,
        "Shaman en-Kor",
        "{1}{W}",
        &["Kor", "Cleric", "Shaman"],
        1,
        2,
    )
    .with_ability(en_kor_redirection())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("{1}{W}: The next time a source of your choice would deal damage to target creature this turn, that damage is dealt to this creature instead."),
    )
}
