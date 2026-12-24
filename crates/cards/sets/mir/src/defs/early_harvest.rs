use crate::ids::EARLY_HARVEST;
use mtg_engine_core::card::{CardDefinition, CardType::Land, Supertype::Basic};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Early Harvest: Target player untaps all basic lands they control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EARLY_HARVEST, "Early Harvest", "{1}{G}{G}").spell(
        vec![TargetSpec::player()],
        Effect::Untap(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(Land)
                .supertype(Basic)
                .controlled_by_target(0),
        )),
    )
}
