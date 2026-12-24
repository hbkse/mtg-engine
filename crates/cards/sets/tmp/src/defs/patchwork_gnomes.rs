use crate::ids::PATCHWORK_GNOMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Patchwork Gnomes: Discard a card: Regenerate this creature. (The next time this creature would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATCHWORK_GNOMES,
        "Patchwork Gnomes",
        "{3}",
        &["Gnome"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Discard a card: Regenerate this creature."),
    )
}
