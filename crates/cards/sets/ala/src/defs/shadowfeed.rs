use crate::ids::SHADOWFEED;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shadowfeed: Exile target card from a graveyard. You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADOWFEED, "Shadowfeed", "{B}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            Effect::gain_life(3),
        ]),
    )
}
