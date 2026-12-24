use crate::ids::ROGUE_ARTIFICIAL_INTELLIGENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Rogue Artificial Intelligence: When this creature enters, choose one —
// • You gain 3 life.
// • Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROGUE_ARTIFICIAL_INTELLIGENCE,
        "Rogue Artificial Intelligence",
        "{4}{B}{B}",
        &["Construct"],
        6,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], Effect::gain_life(3)),
                (vec![], Effect::surveil(2)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• You gain 3 life.\n• Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)"),
    )
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
