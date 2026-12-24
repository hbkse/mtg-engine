use crate::ids::BUBBLE_SMUGGLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bubble Smuggler: Disguise {5}{U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// As this creature is turned face up, put four +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUBBLE_SMUGGLER,
        "Bubble Smuggler",
        "{1}{U}",
        &["Octopus", "Fish"],
        2,
        1,
    )
    .with_ability(Ability::disguise("{5}{U}"))
    // Rule 708.11.
    .with_ability(Ability::as_turned_face_up(
        Effect::plus_one_counters_on_self(4),
    ))
}
