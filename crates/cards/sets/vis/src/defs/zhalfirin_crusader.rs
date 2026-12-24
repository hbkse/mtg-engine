use crate::helpers::*;
use crate::ids::ZHALFIRIN_CRUSADER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zhalfirin Crusader: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZHALFIRIN_CRUSADER,
        "Zhalfirin Crusader",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::any_target()],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
        .with_text("{1}{W}: The next 1 damage that would be dealt to this creature this turn is dealt to any target instead."),
    )
}
