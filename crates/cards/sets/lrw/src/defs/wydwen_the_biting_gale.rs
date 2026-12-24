use crate::helpers::*;
use crate::ids::WYDWEN_THE_BITING_GALE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wydwen, the Biting Gale: Flash
// Flying
// {U}{B}, Pay 1 life: Return Wydwen to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WYDWEN_THE_BITING_GALE,
        "Wydwen, the Biting Gale",
        "{2}{U}{B}",
        &["Faerie", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}{B}"), Cost::PayLife(1)],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{U}{B}, Pay 1 life: Return Wydwen to its owner's hand."),
    )
}
