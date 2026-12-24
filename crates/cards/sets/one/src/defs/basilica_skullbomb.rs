use crate::helpers::*;
use crate::ids::BASILICA_SKULLBOMB;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Basilica Skullbomb: {1}, Sacrifice this artifact: Draw a card.
// {2}{W}, Sacrifice this artifact: Target creature you control gets +2/+2 and gains flying until end of turn. Draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    skullbomb(
        BASILICA_SKULLBOMB,
        "Basilica Skullbomb",
        "{2}{W}",
        "Target creature you control gets +2/+2 and gains flying until end of turn.",
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Flying),
        ]),
    )
}
