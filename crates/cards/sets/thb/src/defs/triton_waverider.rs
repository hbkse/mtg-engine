use crate::helpers::*;
use crate::ids::TRITON_WAVERIDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Triton Waverider: Constellation — Whenever an enchantment you control enters, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRITON_WAVERIDER,
        "Triton Waverider",
        "{3}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            constellation(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Flying),
        )
        .with_text("Constellation — Whenever an enchantment you control enters, this creature gains flying until end of turn."),
    )
}
