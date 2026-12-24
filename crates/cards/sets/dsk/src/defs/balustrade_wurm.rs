use crate::helpers::*;
use crate::ids::BALUSTRADE_WURM;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility,
    Keyword::{Haste, Trample},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Balustrade Wurm: This spell can't be countered.
// Trample, haste
// Delirium — {2}{G}{G}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if there are four or more card types among cards in your graveyard and only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALUSTRADE_WURM,
        "Balustrade Wurm",
        "{3}{G}{G}",
        &["Wurm"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Trample, Haste])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            from_graveyard: true,
            condition: Some(delirium()),
            ..ActivatedAbility::new(
                vec![mana("{2}{G}{G}")],
                vec![],
                return_with_finality_counter(),
            )
        })
        .with_text("Delirium — {2}{G}{G}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if there are four or more card types among cards in your graveyard and only as a sorcery."),
    )
}
