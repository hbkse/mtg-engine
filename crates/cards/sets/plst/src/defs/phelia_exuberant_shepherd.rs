use crate::helpers::*;
use crate::ids::PHELIA_EXUBERANT_SHEPHERD;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phelia, Exuberant Shepherd: Flash
// Whenever Phelia attacks, exile up to one other target nonland permanent. At the beginning of the next end step, return that card to the battlefield under its owner's control. If it entered under your control, put a +1/+1 counter on Phelia.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHELIA_EXUBERANT_SHEPHERD, "Phelia, Exuberant Shepherd", "{1}{W}", &["Dog"], 2, 2)
        .legendary()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(nonland_permanent().other()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 603.7c: the card exiled is fixed as the delayed
                    // trigger is created.
                    at_next_end_step(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }
                        .named("entered"),
                        Effect::when(
                            Condition::Matches {
                                what: Objects::named("entered"),
                                filter: ObjectFilter::permanent().you_control(),
                            },
                            // Rule 400.7: this very permanent.
                            plus_one_counter(Objects::Matching(ObjectFilter::attached_self())),
                        ),
                    ])),
                ]),
            )
            .with_text("Whenever Phelia attacks, exile up to one other target nonland permanent. At the beginning of the next end step, return that card to the battlefield under its owner's control. If it entered under your control, put a +1/+1 counter on Phelia."),
        )
}
