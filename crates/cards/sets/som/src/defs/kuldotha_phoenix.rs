use crate::helpers::*;
use crate::ids::KULDOTHA_PHOENIX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Kuldotha Phoenix: Flying, haste
// Metalcraft — {4}: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control three or more artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KULDOTHA_PHOENIX,
        "Kuldotha Phoenix",
        "{2}{R}{R}{R}",
        &["Phoenix"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        activated(
            vec![mana("{4}")],
            vec![],
            Effect::put_onto_battlefield(Objects::This),
            false,
            true,
            Some(Condition::All(vec![
                metalcraft(),
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
        )
        .with_text("Metalcraft — {4}: Return this card from your graveyard to the battlefield. Activate only during your upkeep and only if you control three or more artifacts."),
    )
}
