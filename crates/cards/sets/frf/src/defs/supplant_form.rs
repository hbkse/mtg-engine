use crate::helpers::*;
use crate::ids::SUPPLANT_FORM;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Supplant Form: Return target creature to its owner's hand. You create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUPPLANT_FORM, "Supplant Form", "{4}{U}{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)).named("returned"),
            // It as it last existed on the battlefield (400.7j).
            token_copy(Objects::named("returned"), Default::default()),
        ]),
    )
}
