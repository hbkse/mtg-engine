use crate::helpers::*;
use crate::ids::OUTRIDER_EN_KOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Outrider en-Kor: Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets -1/-1 until end of turn.)
// {0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OUTRIDER_EN_KOR,
        "Outrider en-Kor",
        "{2}{W}",
        &["Kor", "Rebel", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::flanking())
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![TargetSpec::creature().you_control()],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
        .with_text("{0}: The next 1 damage that would be dealt to this creature this turn is dealt to target creature you control instead."),
    )
}
