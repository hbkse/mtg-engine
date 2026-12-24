use crate::helpers::*;
use crate::ids::BLACKSMITHS_TALENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Blacksmith's Talent: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, create a colorless Equipment artifact token named Sword with "Equipped creature gets +1/+1" and equip {2}.
// {2}{R}: Level 2
// At the beginning of combat on your turn, attach target Equipment you control to up to one target creature you control.
// {3}{R}: Level 3
// During your turn, equipped creatures you control have double strike and haste.
pub fn card() -> CardDefinition {
    let equipped = || ObjectFilter::creature().you_control().equipped(true);
    CardDefinition::class(BLACKSMITHS_TALENT, "Blacksmith's Talent", "{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("blb", token_ids::SWORD), 1),
            )
            .with_text("When this Class enters, create a colorless Equipment artifact token named Sword with \"Equipped creature gets +1/+1\" and equip {2}."),
        )
        .class_level(
            2,
            "{2}{R}",
            vec![
                Ability::triggered(
                    Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                    vec![
                        TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control()),
                        TargetSpec::object(ObjectFilter::creature().you_control()).optional().separate_word(),
                    ],
                    Effect::Attach {
                        what: Objects::Target(0),
                        to: Objects::Target(1),
                    },
                )
                .with_text("At the beginning of combat on your turn, attach target Equipment you control to up to one target creature you control."),
            ],
        )
        .class_level(
            3,
            "{3}{R}",
            vec![
                Ability::as_long_as(
                    Condition::YourTurn,
                    StaticAbility::GrantAbility {
                        filter: equipped(),
                        ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
                    },
                ),
                Ability::as_long_as(
                    Condition::YourTurn,
                    StaticAbility::GrantAbility {
                        filter: equipped(),
                        ability: Box::new(Ability::Keyword(Keyword::Haste)),
                    },
                ),
            ],
        )
}
