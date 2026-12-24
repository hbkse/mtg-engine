use crate::ids::ZOMBIE_SCAVENGERS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zombie Scavengers: Exile the top creature card of your graveyard: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOMBIE_SCAVENGERS,
        "Zombie Scavengers",
        "{2}{B}",
        &["Zombie"],
        3,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::ExileMatching(
                ObjectFilter::top_creature_card_of_your_graveyard(),
            )],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Exile the top creature card of your graveyard: Regenerate this creature."),
    )
}
