use crate::helpers::*;
use crate::ids::FACE_YOURSELF;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Face Yourself: For each creature target player controls, create a token that's a copy of that creature, except it has haste and "At the beginning of the end step, if you don't control a planeswalker, sacrifice this token."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FACE_YOURSELF, "Face Yourself", "{5}{R}{R}").spell(
        vec![TargetSpec::player()],
        Effect::CreateTokenCopies {
            attached_to: None,
            tapped: false,
            of: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
            count: Amount::Fixed(1),
            extra: vec![
                Ability::Keyword(Haste),
                Ability::triggered_if(
                    Trigger::step_begins(mtg_engine_core::turn::Step::End, Who::Any),
                    Condition::Not(Box::new(you_control_one(
                        ObjectFilter::permanent()
                            .with_type(CardType::Planeswalker)
                            .you_control(),
                    ))),
                    vec![],
                    Effect::sacrifice(Objects::This),
                )
                .with_text("At the beginning of the end step, if you don't control a planeswalker, sacrifice this token."),
            ],
            extra_subtypes: vec![],
            player: None,
            except: Default::default(),
},
    )
}
