use crate::helpers::*;
use crate::ids::GOUGED_ZEALOT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Gouged Zealot: Reach
// Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to each creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOUGED_ZEALOT,
        "Gouged Zealot",
        "{3}{R}",
        &["Cyclops", "Berserker"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        // Rule 603.4: checked again as it resolves (ruling).
        Ability::triggered_if(
            Trigger::this_attacks(),
            delirium(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
                ),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, this creature deals 1 damage to each creature defending player controls."),
    )
}
