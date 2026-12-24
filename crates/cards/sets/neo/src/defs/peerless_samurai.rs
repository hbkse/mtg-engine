use crate::helpers::*;
use crate::ids::PEERLESS_SAMURAI;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Peerless Samurai: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever a Samurai or Warrior you control attacks alone, the next spell you cast this turn costs {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEERLESS_SAMURAI,
        "Peerless Samurai",
        "{2}{R}",
        &["Human", "Samurai"],
        2,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![],
            Effect::NextSpellThisTurn {
                spells: ObjectFilter::spell(),
                ability: Box::new(Ability::CostsLess {
                    amount: 1,
                    per: None,
                    condition: None,
                }),
            },
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, the next spell you cast this turn costs {1} less to cast."),
    )
}
