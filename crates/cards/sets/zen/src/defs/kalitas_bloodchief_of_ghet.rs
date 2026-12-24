use crate::helpers::*;
use crate::ids::KALITAS_BLOODCHIEF_OF_GHET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kalitas, Bloodchief of Ghet: {B}{B}{B}, {T}: Destroy target creature. If that creature dies this way, create a black Vampire creature token. Its power is equal to that creature's power and its toughness is equal to that creature's toughness.
pub fn card() -> CardDefinition {
    let of_target = |what| Amount::Quantity {
        of: Objects::Target(0),
        what,
    };
    CardDefinition::creature(
        KALITAS_BLOODCHIEF_OF_GHET,
        "Kalitas, Bloodchief of Ghet",
        "{5}{B}{B}",
        &["Vampire", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}{B}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::dies(ObjectFilter::creature()),
                        window: Window::ThisResolution,
                    },
                    // Rule 608.2h: the creature's last-known power and toughness.
                    Effect::sized_tokens_pt(
                        token("zen", token_ids::VAMPIRE_X_X_BLACK),
                        Amount::Fixed(1),
                        of_target(Quantity::Power),
                        of_target(Quantity::Toughness),
                    ),
                ),
            ]),
        )
        .with_text("{B}{B}{B}, {T}: Destroy target creature. If that creature dies this way, create a black Vampire creature token. Its power is equal to that creature's power and its toughness is equal to that creature's toughness."),
    )
}
