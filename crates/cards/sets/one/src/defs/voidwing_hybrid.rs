use crate::ids::VOIDWING_HYBRID;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Voidwing Hybrid: Flying
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When you proliferate, return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOIDWING_HYBRID,
        "Voidwing Hybrid",
        "{U}{B}",
        &["Phyrexian", "Bat"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::toxic(1))
    .with_ability(
        // Rule 113.6k: it works only from the graveyard.
        Ability::triggered_from_graveyard(
            Trigger::proliferates(Who::You),
            None,
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When you proliferate, return this card from your graveyard to your hand."),
    )
}
