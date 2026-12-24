use crate::ids::NANOGENE_CONVERSION;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nanogene Conversion: Choose target creature you control. Each other creature becomes a copy of that creature until end of turn, except it isn't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NANOGENE_CONVERSION, "Nanogene Conversion", "{3}{U}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::BecomeCopy {
            what: Objects::Matching(ObjectFilter::creature().other_than_target(0)),
            of: Objects::Target(0),
            except: CopyExceptions {
                not_legendary: true,
                ..Default::default()
            },
            keep_this_ability: false,
            until_end_of_turn: true,
        },
    )
}
