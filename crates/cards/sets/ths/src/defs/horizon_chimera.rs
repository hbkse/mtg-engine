use crate::ids::HORIZON_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Horizon Chimera: Flash
// Flying, trample
// Whenever you draw a card, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HORIZON_CHIMERA,
        "Horizon Chimera",
        "{2}{G}{U}",
        &["Chimera"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::triggered(Trigger::draws(Who::You, None), vec![], Effect::gain_life(1))
            .with_text("Whenever you draw a card, you gain 1 life."),
    )
}
