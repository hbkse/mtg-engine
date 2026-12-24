use crate::ids::ELADAMRIS_VINEYARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Eladamri's Vineyard: At the beginning of each player's first main phase, that player adds {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELADAMRIS_VINEYARD, "Eladamri's Vineyard", "{G}").with_ability(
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
