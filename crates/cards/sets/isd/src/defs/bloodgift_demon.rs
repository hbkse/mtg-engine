use crate::helpers::*;
use crate::ids::BLOODGIFT_DEMON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Bloodgift Demon: Flying
// At the beginning of your upkeep, target player draws a card and loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODGIFT_DEMON,
        "Bloodgift Demon",
        "{3}{B}{B}",
        &["Demon"],
        5,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                lose(1, PlayerRef::Target(0)),
            ]),
        )
        .with_text("At the beginning of your upkeep, target player draws a card and loses 1 life."),
    )
}
