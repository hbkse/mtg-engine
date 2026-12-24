use crate::helpers::*;
use crate::ids::KJELDORAN_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Kjeldoran Dead: When this creature enters, sacrifice a creature.
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KJELDORAN_DEAD, "Kjeldoran Dead", "{B}", &["Skeleton"], 3, 1)
        .with_ability(
            Ability::when_enters(Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: creatures_you_control(),
                count: Amount::Fixed(1),
            })
            .with_text("When this creature enters, sacrifice a creature."),
        )
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
}
