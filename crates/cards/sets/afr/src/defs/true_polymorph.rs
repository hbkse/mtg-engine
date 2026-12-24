use crate::helpers::*;
use crate::ids::TRUE_POLYMORPH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// True Polymorph: Target artifact or creature becomes a copy of another target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRUE_POLYMORPH, "True Polymorph", "{4}{U}{U}").spell(
        vec![
            TargetSpec::object(artifact_or_creature()),
            TargetSpec::object(artifact_or_creature().other_than_target(0)),
        ],
        Effect::BecomeCopy {
            what: Objects::Target(0),
            of: Objects::Target(1),
            except: Default::default(),
            keep_this_ability: false,
            until_end_of_turn: false,
        },
    )
}
