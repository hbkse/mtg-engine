use crate::helpers::*;
use crate::ids::GOLLUM_PATIENT_PLOTTER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Gollum, Patient Plotter: When Gollum leaves the battlefield, the Ring tempts you.
// {B}, Sacrifice a creature: Return this card from your graveyard to your hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLLUM_PATIENT_PLOTTER,
        "Gollum, Patient Plotter",
        "{1}{B}",
        &["Halfling", "Horror"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_leaves(), vec![], Effect::ring_tempts_you())
            .with_text("When Gollum leaves the battlefield, the Ring tempts you."),
    )
    .with_ability(
        from_graveyard(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::ReturnToHand(Objects::This),
            true,
        )
        .with_text("{B}, Sacrifice a creature: Return this card from your graveyard to your hand. Activate only as a sorcery."),
    )
}
