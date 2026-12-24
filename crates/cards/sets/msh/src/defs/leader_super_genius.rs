use crate::ids::LEADER_SUPER_GENIUS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Leader, Super-Genius: If a creature you control would connive, instead you draw a card, then that creature connives.
// At the beginning of combat on your turn, target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEADER_SUPER_GENIUS,
        "Leader, Super-Genius",
        "{2}{U}{U}",
        &["Gamma", "Scientist", "Villain"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Connive {
            what: ObjectFilter::creature().you_control(),
        },
        instead: Instead::EffectThenEvent(Box::new(Effect::draw(1))),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::connive_objects(Objects::Target(0)),
        )
        .with_text("At the beginning of combat on your turn, target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)"),
    )
}
