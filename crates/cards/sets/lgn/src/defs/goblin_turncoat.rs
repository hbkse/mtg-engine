use crate::helpers::*;
use crate::ids::GOBLIN_TURNCOAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Goblin Turncoat: Sacrifice a Goblin: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_TURNCOAT,
        "Goblin Turncoat",
        "{1}{B}",
        &["Goblin", "Mercenary"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![sacrifice_a("Goblin")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("Sacrifice a Goblin: Regenerate this creature."),
    )
}
