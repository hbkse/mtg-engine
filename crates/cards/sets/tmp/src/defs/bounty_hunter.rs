use crate::helpers::*;
use crate::ids::BOUNTY_HUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bounty Hunter: {T}: Put a bounty counter on target nonblack creature.
// {T}: Destroy target creature with a bounty counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUNTY_HUNTER,
        "Bounty Hunter",
        "{2}{B}{B}",
        &["Human", "Archer", "Minion"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            put_counters(Objects::Target(0), named("bounty"), 1),
        )
        .with_text("{T}: Put a bounty counter on target nonblack creature."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_counter(named("bounty")),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature with a bounty counter on it."),
    )
}
