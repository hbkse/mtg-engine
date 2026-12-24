use crate::ids::DATA_EXPLORING_HUMANITY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Data, Exploring Humanity: Seek out — Whenever you draw your second card each turn, discover 4. (Exile cards from the top of your library until you exile a nonland card with mana value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DATA_EXPLORING_HUMANITY,
        "Data, Exploring Humanity",
        "{4}{U}",
        &["Android", "Scientist"],
        4,
        4,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::Fixed(4)),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, discover 4."),
    )
}
