use crate::helpers::*;
use crate::ids::LITA_LITTLE_ORPHAN_AMPHIBIAN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lita, Little Orphan Amphibian: Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this turn.
// • Put a +1/+1 counter on Lita.
// • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// • Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LITA_LITTLE_ORPHAN_AMPHIBIAN,
        "Lita, Little Orphan Amphibian",
        "{1}{W}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            another_creature_enters(),
            None,
            vec![
                (vec![], Effect::plus_one_counters_on_self(1)),
                (
                    vec![],
                    Effect::create_tokens(token("tmt", token_ids::FOOD), 1),
                ),
                (vec![], Effect::scry(1)),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text("Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this turn."),
    )
}
