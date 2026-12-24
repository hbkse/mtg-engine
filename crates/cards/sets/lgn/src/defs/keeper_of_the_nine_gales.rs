use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_NINE_GALES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keeper of the Nine Gales: Flying
// {T}, Tap two untapped Birds you control: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_NINE_GALES,
        "Keeper of the Nine Gales",
        "{2}{U}",
        &["Bird", "Wizard"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::tap_matching(of_type("Bird").you_control(), 2),
            ],
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "{T}, Tap two untapped Birds you control: Return target permanent to its owner's hand.",
        ),
    )
}
