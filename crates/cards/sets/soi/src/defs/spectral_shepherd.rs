use crate::helpers::*;
use crate::ids::SPECTRAL_SHEPHERD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spectral Shepherd: Flying
// {1}{U}: Return target Spirit you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_SHEPHERD,
        "Spectral Shepherd",
        "{2}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Spirit").you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{U}: Return target Spirit you control to its owner's hand."),
    )
}
