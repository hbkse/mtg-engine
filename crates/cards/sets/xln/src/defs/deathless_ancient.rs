use crate::helpers::*;
use crate::ids::DEATHLESS_ANCIENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deathless Ancient: Flying
// Tap three untapped Vampires you control: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHLESS_ANCIENT,
        "Deathless Ancient",
        "{4}{B}{B}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(graveyard_ability(
        vec![Cost::tap_matching(ObjectFilter::permanent()
                .subtype("Vampire")
                .you_control()
                .tapped(false), 3)],
        Effect::ReturnToHand(Objects::This),
        None,
        "Tap three untapped Vampires you control: Return this card from your graveyard to your hand.",
    ))
}
