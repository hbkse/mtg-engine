use crate::ids::LONG_RIVERS_PULL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Long River's Pull: Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a card before its other effects.)
// Counter target creature spell. If the gift was promised, instead counter target spell.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LONG_RIVERS_PULL, "Long River's Pull", "{U}{U}")
        .gift(Gift::Card)
        .spell(
            vec![
                TargetSpec::creature_spell().unless_gift_promised(),
                TargetSpec::spell().if_gift_promised(),
            ],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: None,
            },
        )
}
