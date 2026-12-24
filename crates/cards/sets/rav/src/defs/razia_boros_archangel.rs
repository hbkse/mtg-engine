use crate::helpers::*;
use crate::ids::RAZIA_BOROS_ARCHANGEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Razia, Boros Archangel: Flying, vigilance, haste
// {T}: The next 3 damage that would be dealt to target creature you control this turn is dealt to another target creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZIA_BOROS_ARCHANGEL,
        "Razia, Boros Archangel",
        "{4}{R}{R}{W}{W}",
        &["Angel"],
        6,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::creature(),
            ],
            DamageShield::to(DamageTo::Target(0))
                .next(Amount::Fixed(3))
                .redirect_to(DamageTo::Target(1))
                .effect(),
        )
        .with_text("{T}: The next 3 damage that would be dealt to target creature you control this turn is dealt to another target creature instead."),
    )
}
