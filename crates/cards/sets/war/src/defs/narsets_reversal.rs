use crate::helpers::*;
use crate::ids::NARSETS_REVERSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Narset's Reversal: Copy target instant or sorcery spell, then return it to its owner's hand. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NARSETS_REVERSAL, "Narset's Reversal", "{U}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_spell())],
        Effect::seq(vec![
            // Rule 707.10c: the copy's controller may choose new targets.
            Effect::copy_spell(0),
            Effect::ReturnToHand(Objects::Target(0)),
        ]),
    )
}
