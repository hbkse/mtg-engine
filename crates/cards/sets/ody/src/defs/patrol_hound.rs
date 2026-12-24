use crate::ids::PATROL_HOUND;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Patrol Hound: Discard a card: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PATROL_HOUND, "Patrol Hound", "{1}{W}", &["Dog"], 2, 2).with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("Discard a card: This creature gains first strike until end of turn."),
    )
}
