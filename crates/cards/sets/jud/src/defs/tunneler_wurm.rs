use crate::ids::TUNNELER_WURM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tunneler Wurm: Discard a card: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TUNNELER_WURM, "Tunneler Wurm", "{6}{G}{G}", &["Wurm"], 6, 6)
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("Discard a card: Regenerate this creature."),
        )
}
