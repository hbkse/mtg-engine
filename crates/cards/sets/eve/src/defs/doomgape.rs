use crate::helpers::*;
use crate::ids::DOOMGAPE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Doomgape: Trample
// At the beginning of your upkeep, sacrifice a creature. You gain life equal to that creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMGAPE,
        "Doomgape",
        "{4}{B/G}{B/G}{B/G}",
        &["Elemental"],
        10,
        10,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: creatures_you_control(),
                    count: Amount::Fixed(1),
                }.named("sacrificed"),
                // Rule 608.2h: its toughness as it last existed.
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::named("sacrificed"),
                        what: Quantity::Toughness,
                    },
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, sacrifice a creature. You gain life equal to that creature's toughness."),
    )
}
