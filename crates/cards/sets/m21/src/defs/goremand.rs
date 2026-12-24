use crate::helpers::*;
use crate::ids::GOREMAND;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Flying, Trample},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Goremand: As an additional cost to cast this spell, sacrifice a creature.
// Flying
// Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// When this creature enters, each opponent sacrifices a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOREMAND, "Goremand", "{4}{B}{B}", &["Demon"], 5, 5)
        // Rule 601.2b: an additional cost.
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .with_keywords(&[Flying, Trample])
        .with_ability(
            Ability::when_enters(Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            })
            .with_text("When this creature enters, each opponent sacrifices a creature."),
        )
}
