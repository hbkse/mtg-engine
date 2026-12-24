use crate::helpers::*;
use crate::ids::DEFIANT_SURVIVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Defiant Survivor: Survival — At the beginning of your second main phase, if this creature is tapped, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFIANT_SURVIVOR,
        "Defiant Survivor",
        "{2}{G}",
        &["Human", "Survivor"],
        3,
        2,
    )
    .with_ability(survival(
        vec![],
        Effect::manifest_dread(),
        "Survival — At the beginning of your second main phase, if this creature is tapped, manifest dread.",
    ))
}
