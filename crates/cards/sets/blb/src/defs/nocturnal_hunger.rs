use crate::helpers::*;
use crate::ids::NOCTURNAL_HUNGER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Nocturnal Hunger: Gift a Food (You may promise an opponent a gift as you cast this spell. If you do, they create a Food token before its other effects. It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Destroy target creature. If the gift wasn't promised, you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOCTURNAL_HUNGER, "Nocturnal Hunger", "{2}{B}")
        .gift(Gift::Food)
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(
                    Condition::Not(Box::new(Condition::GiftPromised)),
                    lose(2, PlayerRef::Controller),
                ),
            ]),
        )
}
