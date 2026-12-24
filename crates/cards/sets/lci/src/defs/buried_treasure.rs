use crate::helpers::*;
use crate::ids::BURIED_TREASURE;
use crate::tokens::sacrifice_for_mana;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Buried Treasure: {T}, Sacrifice this artifact: Add one mana of any color.
// {5}, Exile this card from your graveyard: Discover 5. Activate only as a sorcery. (Exile cards from the top of your library until you exile a nonland card with mana value 5 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BURIED_TREASURE, "Buried Treasure", "{2}")
        .with_subtypes(&["Treasure"])
        .with_ability(sacrifice_for_mana(1))
        .with_ability(
            from_graveyard(
                vec![mana("{5}"), Cost::ExileThis],
                vec![],
                Effect::discover(PlayerRef::Controller, Amount::Fixed(5)),
                true,
            )
            .with_text(
                "{5}, Exile this card from your graveyard: Discover 5. Activate only as a sorcery.",
            ),
        )
}
