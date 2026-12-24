use crate::helpers::*;
use crate::ids::ATRAXAS_SKITTERFANG;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Atraxa's Skitterfang: This creature enters with three oil counters on it.
// At the beginning of combat on your turn, you may remove an oil counter from this creature. When you do, target creature you control gains your choice of flying, vigilance, deathtouch, or lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATRAXAS_SKITTERFANG,
        "Atraxa's Skitterfang",
        "{3}",
        &["Phyrexian", "Insect"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(3),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: oil(),
                            count: Amount::Fixed(1),
                        },
                        // Rule 603.12: "when you do".
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(creatures_you_control())],
                            effect: Box::new(Effect::ChoiceOf(
                                [
                                    Keyword::Flying,
                                    Keyword::Vigilance,
                                    Keyword::Deathtouch,
                                    Keyword::Lifelink,
                                ]
                                .into_iter()
                                .map(|k| Effect::gain_keyword(Objects::Target(0), k))
                                .collect(),
                            )),
                        },
                    ])),
                },
        )
        .with_text("At the beginning of combat on your turn, you may remove an oil counter from this creature. When you do, target creature you control gains your choice of flying, vigilance, deathtouch, or lifelink until end of turn."),
    )
}
