use crate::helpers::*;
use crate::ids::KOTORI_PILOT_PRODIGY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Kotori, Pilot Prodigy: Vehicles you control have crew 2.
// At the beginning of combat on your turn, target artifact creature you control gains lifelink and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KOTORI_PILOT_PRODIGY,
        "Kotori, Pilot Prodigy", "{1}{W}{U}", &["Moonfolk", "Pilot"], 2, 4)
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Vehicle").you_control(),
        ability: Box::new(Ability::crew(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target artifact creature you control gains lifelink and vigilance until end of turn."),
    )
}
