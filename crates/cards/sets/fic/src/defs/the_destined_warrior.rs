use crate::helpers::*;
use crate::ids::THE_DESTINED_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Destined Warrior: First strike, vigilance, menace
// Cleric, Rogue, Warrior, and Wizard spells you cast cost {1} less to cast.
// At the beginning of combat on your turn, creatures you control get +1/+0 until end of turn. If you have a full party, creatures you control get +3/+0 until end of turn instead.
pub fn card() -> CardDefinition {
    let team = |power: i32| pump_team(power, 0);
    CardDefinition::creature(THE_DESTINED_WARRIOR, "The Destined Warrior", "{1}{W}{U}{B}", &["Human", "Warrior"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance, Keyword::Menace])
        // One list: a spell with several of these types costs {1} less.
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .subtype("Cleric")
                .subtype("Rogue")
                .subtype("Warrior")
                .subtype("Wizard"),
            amount: 1,
            per: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::if_else(full_party(), team(3), team(1)),
            )
            .with_text("At the beginning of combat on your turn, creatures you control get +1/+0 until end of turn. If you have a full party, creatures you control get +3/+0 until end of turn instead."),
        )
}
