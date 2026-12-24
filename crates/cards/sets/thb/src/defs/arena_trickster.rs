use crate::helpers::*;
use crate::ids::ARENA_TRICKSTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Arena Trickster: Whenever you cast your first spell during each opponent's turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARENA_TRICKSTER,
        "Arena Trickster",
        "{3}{R}",
        &["Human", "Shaman"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, put a +1/+1 counter on this creature."),
    )
}
