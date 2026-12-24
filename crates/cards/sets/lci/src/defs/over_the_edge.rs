use crate::helpers::*;
use crate::ids::OVER_THE_EDGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Over the Edge: Choose one —
// • Destroy target artifact or enchantment.
// • Target creature you control explores, then it explores again. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into your graveyard. Then repeat this process.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVER_THE_EDGE, "Over the Edge", "{1}{G}").modal(vec![
        (
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(creatures_you_control())],
            Effect::Repeat {
                times: Amount::Fixed(2),
                effect: Box::new(Effect::explores(Objects::Target(0))),
            },
        ),
    ])
}
