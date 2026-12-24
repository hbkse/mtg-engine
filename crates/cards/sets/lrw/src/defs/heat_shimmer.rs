use crate::ids::HEAT_SHIMMER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Heat Shimmer: Create a token that's a copy of target creature, except it has haste and "At the beginning of the end step, exile this token."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HEAT_SHIMMER, "Heat Shimmer", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::CreateTokenCopies {
            attached_to: None,
            of: Objects::Target(0),
            count: Amount::Fixed(1),
            extra: vec![
                Ability::Keyword(Keyword::Haste),
                // Rule 707.9a: the granted trigger is "this token's".
                Ability::triggered(
                    Trigger::step_begins(Step::End, Who::Any),
                    vec![],
                    Effect::exile(Objects::This),
                )
                .with_text("At the beginning of the end step, exile this token."),
            ],
            extra_subtypes: vec![],
            player: None,
            except: CopyExceptions::default(),
            tapped: false,
        },
    )
}
