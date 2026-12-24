use crate::ids::FOOT_NINJAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Foot Ninjas: Sneak {3}{W/B} (You may cast this spell for {3}{W/B} if you also return an unblocked attacker you control to hand during the declare blockers step. It enters tapped and attacking.)
// When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOOT_NINJAS,
        "Foot Ninjas",
        "{4}{W/B}{W/B}",
        &["Human", "Ninja"],
        5,
        5,
    )
    .with_ability(Ability::sneak("{3}{W/B}"))
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
