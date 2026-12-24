use crate::helpers::*;
use crate::ids::MIRRORFORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirrorform: Each nonland permanent you control becomes a copy of target non-Aura permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MIRRORFORM, "Mirrorform", "{4}{U}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_subtype("Aura"),
        )],
        // Rules 707.2 / 707.4: indefinitely (no duration stated).
        Effect::BecomeCopy {
            what: Objects::Matching(nonland_permanent().you_control()),
            of: Objects::Target(0),
            except: Default::default(),
            keep_this_ability: false,
            until_end_of_turn: false,
        },
    )
}
