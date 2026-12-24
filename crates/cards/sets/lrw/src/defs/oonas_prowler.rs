use crate::ids::OONAS_PROWLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Oona's Prowler: Flying
// Discard a card: This creature gets -2/-0 until end of turn. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OONAS_PROWLER,
        "Oona's Prowler",
        "{1}{B}",
        &["Faerie", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 602.1b: any player may activate it and pays its cost.
        Ability::Activated(ActivatedAbility {
            activator: Activator::AnyPlayer,
            ..ActivatedAbility::new(
                vec![Cost::DiscardCard],
                vec![],
                Effect::pump_self(-2, 0),
            )
        })
        .with_text("Discard a card: This creature gets -2/-0 until end of turn. Any player may activate this ability."),
    )
}
