use crate::helpers::*;
use crate::ids::DORMANT_GROVE_GNARLED_GROVESTRIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Dormant Grove: At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if that creature has toughness 6 or greater, transform this enchantment.
// // Gnarled Grovestrider: Vigilance
// Other creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DORMANT_GROVE_GNARLED_GROVESTRIDER, "Dormant Grove", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Target(0)),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature().min_toughness(6),
                        },
                        Effect::Transform(Objects::This),
                    ),
                ]),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control. Then if that creature has toughness 6 or greater, transform this enchantment."),
        )
        .with_back_face(
            CardDefinition::creature(
                DORMANT_GROVE_GNARLED_GROVESTRIDER,
                "Gnarled Grovestrider",
                "",
                &["Treefolk"],
                3,
                6,
            )
            .with_color_indicator(&[Color::Green])
            .with_keywords(&[Keyword::Vigilance])
            .with_ability(Ability::grant(
                creatures_you_control().other(),
                Keyword::Vigilance,
            )),
        )
}
