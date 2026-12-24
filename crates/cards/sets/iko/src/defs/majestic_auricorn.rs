use crate::ids::MAJESTIC_AURICORN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Majestic Auricorn: Mutate {3}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Vigilance
// Whenever this creature mutates, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAJESTIC_AURICORN,
        "Majestic Auricorn",
        "{4}{W}",
        &["Unicorn"],
        4,
        4,
    )
    .mutate("{3}{W}")
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(Trigger::this_mutates(), vec![], Effect::gain_life(4))
            .with_text("Whenever this creature mutates, you gain 4 life."),
    )
}
