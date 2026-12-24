use crate::helpers::*;
use crate::ids::ORCISH_HEALER;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orcish Healer: {R}{R}, {T}: Target creature can't be regenerated this turn.
// {B}{B}{R}, {T}: Regenerate target black or green creature.
// {R}{G}{G}, {T}: Regenerate target black or green creature.
pub fn card() -> CardDefinition {
    let black_or_green = || {
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .color(Color::Black)
                .color(Color::Green),
        )]
    };
    CardDefinition::creature(
        ORCISH_HEALER,
        "Orcish Healer",
        "{R}{R}",
        &["Orc", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
        )
        .with_text("{R}{R}, {T}: Target creature can't be regenerated this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}{R}"), Cost::Tap],
            black_or_green(),
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{B}{B}{R}, {T}: Regenerate target black or green creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}{G}{G}"), Cost::Tap],
            black_or_green(),
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{R}{G}{G}, {T}: Regenerate target black or green creature."),
    )
}
