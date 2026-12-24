use crate::helpers::*;
use crate::ids::FLEETING_REFLECTION;
use mtg_engine_core::ability::{CopyExceptions, Keyword::Hexproof};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fleeting Reflection: Target creature you control gains hexproof until end of turn. Untap that creature. Until end of turn, it becomes a copy of up to one other target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLEETING_REFLECTION, "Fleeting Reflection", "{1}{U}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(ObjectFilter::creature().other_than_target(0)).optional(),
        ],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Hexproof),
            Effect::Untap(Objects::Target(0)),
            Effect::BecomeCopy {
                what: Objects::Target(0),
                of: Objects::Target(1),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ]),
    )
}
