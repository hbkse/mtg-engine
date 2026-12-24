use crate::ids::PATHRAZER_OF_ULAMOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Pathrazer of Ulamog: Annihilator 3 (Whenever this creature attacks, defending player sacrifices three permanents of their choice.)
// This creature can't be blocked except by three or more creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PATHRAZER_OF_ULAMOG,
        "Pathrazer of Ulamog",
        "{11}",
        &["Eldrazi"],
        9,
        9,
    )
    .with_ability(Ability::annihilator(3))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MinBlockers(3),
    }))
}
