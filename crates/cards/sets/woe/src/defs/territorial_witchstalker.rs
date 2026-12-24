use crate::helpers::*;
use crate::ids::TERRITORIAL_WITCHSTALKER;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Territorial Witchstalker: Defender
// At the beginning of combat on your turn, if you control a creature with power 4 or greater, this creature gets +1/+0 until end of turn and can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TERRITORIAL_WITCHSTALKER,
        "Territorial Witchstalker",
        "{1}{G}",
        &["Wolf"],
        2,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            you_control_one(ObjectFilter::creature().you_control().min_power(4)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                // Rule 702.3b.
                Effect::gain_ability(
                    Objects::This,
                    Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                        filter: ObjectFilter::attached_self(),
                    }),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you control a creature with power 4 or greater, this creature gets +1/+0 until end of turn and can attack this turn as though it didn't have defender."),
    )
}
