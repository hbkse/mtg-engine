use crate::ids::MAGUS_OF_THE_VINEYARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Magus of the Vineyard: At the beginning of each player's first main phase, that player adds {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_VINEYARD,
        "Magus of the Vineyard",
        "{G}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PrecombatMain, Who::Any),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Green,
                    ManaType::Green,
                ]))),
            },
        )
        .with_text("At the beginning of each player's first main phase, that player adds {G}{G}."),
    )
}
