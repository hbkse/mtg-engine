use crate::helpers::*;
use crate::ids::GIANT_MAN_GARGANTUAN_GENIUS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// Giant-Man, Gargantuan Genius: Reach
// At the beginning of your first main phase, add {G} for each creature you control with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_MAN_GARGANTUAN_GENIUS, "Giant-Man, Gargantuan Genius", "{3}{G}{G}", &["Human", "Scientist", "Hero"], 6, 6)
        .legendary()
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Green,
                    filter: creatures_you_control().min_power(4),
                }),
            )
            .with_text("At the beginning of your first main phase, add {G} for each creature you control with power 4 or greater."),
        )
}
