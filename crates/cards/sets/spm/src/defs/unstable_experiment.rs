use crate::ids::UNSTABLE_EXPERIMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Unstable Experiment: Target player draws a card, then up to one target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNSTABLE_EXPERIMENT, "Unstable Experiment", "{1}{U}").spell(
        vec![
            TargetSpec::player(),
            TargetSpec::creature().you_control().optional(),
        ],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
            Effect::connive_objects(Objects::Target(1)),
        ]),
    )
}
