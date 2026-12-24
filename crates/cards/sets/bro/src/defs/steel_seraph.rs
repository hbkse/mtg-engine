use crate::ids::STEEL_SERAPH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Steel Seraph: Prototype {1}{W}{W} — 3/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// Flying
// At the beginning of combat on your turn, target creature you control gains your choice of flying, vigilance, or lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEEL_SERAPH, "Steel Seraph", "{6}", &["Angel"], 5, 4)
        .also_type(CardType::Artifact)
        .with_prototype("{1}{W}{W}", 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                Effect::ChoiceOf(vec![
                    Effect::gain_keyword(Objects::Target(0), Flying),
                    Effect::gain_keyword(Objects::Target(0), Vigilance),
                    Effect::gain_keyword(Objects::Target(0), Lifelink),
                ]),
            )
            .with_text("At the beginning of combat on your turn, target creature you control gains your choice of flying, vigilance, or lifelink until end of turn."),
        )
}
