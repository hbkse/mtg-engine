use crate::helpers::*;
use crate::ids::GUMDROP_POISONER_TEMPT_WITH_TREATS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Gumdrop Poisoner: Lifelink
// When this creature enters, up to one target creature gets -X/-X until end of turn, where X is the amount of life you gained this turn.
// // Tempt with Treats: Create a Food token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let x = || Amount::Scaled(Box::new(Amount::life_gained_this_turn()), -1);
    CardDefinition::creature(
        GUMDROP_POISONER_TEMPT_WITH_TREATS,
        "Gumdrop Poisoner",
        "{2}{B}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::Pump {
                what: Objects::Target(0),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("When this creature enters, up to one target creature gets -X/-X until end of turn, where X is the amount of life you gained this turn."),
    )
    .with_adventure(
        CardDefinition::instant(
            GUMDROP_POISONER_TEMPT_WITH_TREATS,
            "Tempt with Treats",
            "{B}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::create_tokens(token("woe", token_ids::FOOD), 1),
        ),
    )
}
