use crate::ids::PRIMORDIAL_GNAWER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Primordial Gnawer: When this creature dies, discover 3. (Exile cards from the top of your library until you exile a nonland card with mana value 3 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMORDIAL_GNAWER,
        "Primordial Gnawer",
        "{4}{B}",
        &["Insect", "Horror"],
        5,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::Fixed(3)),
        )
        .with_text("When this creature dies, discover 3."),
    )
}
