use crate::ids::CRUMBLING_COLOSSUS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Crumbling Colossus: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// When this creature attacks, sacrifice it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRUMBLING_COLOSSUS,
        "Crumbling Colossus",
        "{5}",
        &["Golem"],
        7,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    .with_ability(
        // Rule 511.2: a delayed trigger as the end of combat step begins;
        // it finds the creature only if it's still on the battlefield.
        Ability::when_attacks(Effect::delayed(
            DelayedAt::EndOfCombat,
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        ))
        .with_text("When this creature attacks, sacrifice it at end of combat."),
    )
}
