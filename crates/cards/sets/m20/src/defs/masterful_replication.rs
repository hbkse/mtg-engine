use crate::helpers::*;
use crate::ids::MASTERFUL_REPLICATION;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Masterful Replication: Choose one —
// • Create two 3/3 colorless Golem artifact creature tokens.
// • Choose target artifact you control. Each other artifact you control becomes a copy of that artifact until end of turn.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::instant(MASTERFUL_REPLICATION, "Masterful Replication", "{5}{U}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("m20", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT), 2),
        ),
        (
            vec![TargetSpec::object(artifacts())],
            // Rule 707.2: each becomes a copy of the target's copiable
            // values.
            Effect::BecomeCopy {
                what: Objects::Matching(artifacts().other_than_target(0)),
                of: Objects::Target(0),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ),
    ])
}
