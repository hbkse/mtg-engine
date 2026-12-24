use crate::helpers::*;
use crate::ids::RESURRECTED_CULTIST;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;

// Resurrected Cultist: Delirium — {2}{B}{B}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if there are four or more card types among cards in your graveyard and only as a sorcery. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESURRECTED_CULTIST,
        "Resurrected Cultist",
        "{2}{B}",
        &["Human", "Cleric"],
        4,
        1,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            from_graveyard: true,
            condition: Some(delirium()),
            ..ActivatedAbility::new(vec![mana("{2}{B}{B}")], vec![], return_with_finality_counter())
        })
        .with_text("Delirium — {2}{B}{B}: Return this card from your graveyard to the battlefield with a finality counter on it. Activate only if there are four or more card types among cards in your graveyard and only as a sorcery."),
    )
}
