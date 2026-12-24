use crate::ids::HELL_MONGREL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hell Mongrel: Discard a card: This creature gets +1/+1 until end of turn.
// Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELL_MONGREL,
        "Hell Mongrel",
        "{3}{B}",
        &["Nightmare", "Dog"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(vec![Cost::DiscardCard], vec![], Effect::pump_self(1, 1))
            .with_text("Discard a card: This creature gets +1/+1 until end of turn."),
    )
    .with_ability(Ability::madness("{2}{B}"))
}
