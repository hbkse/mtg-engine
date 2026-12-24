use crate::helpers::*;
use crate::ids::SKAAB_GOLIATH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Skaab Goliath: As an additional cost to cast this spell, exile two creature cards from your graveyard.
// Trample
pub fn card() -> CardDefinition {
    // Rules 601.2b, 118.3: two costs, two different cards.
    let exile = || Ability::AdditionalCost(Cost::ExileMatching(creature_card_in_your_graveyard()));
    CardDefinition::creature(
        SKAAB_GOLIATH,
        "Skaab Goliath",
        "{5}{U}",
        &["Zombie", "Giant"],
        6,
        9,
    )
    .with_ability(exile())
    .with_ability(exile())
    .with_keywords(&[Trample])
}
