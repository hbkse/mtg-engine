use crate::ids::CRUMB_AND_GET_IT;
use mtg_engine_core::ability::Keyword::Indestructible;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mechanics::gift::Gift;
use mtg_engine_core::target::TargetSpec;

// Crumb and Get It: Gift a Food (You may promise an opponent a gift as you cast this spell. If you do, they create a Food token before its other effects. It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Target creature you control gets +2/+2 until end of turn. If the gift was promised, that creature also gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUMB_AND_GET_IT, "Crumb and Get It", "{W}")
        .gift(Gift::Food)
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::when(
                    Condition::GiftPromised,
                    Effect::gain_keyword(Objects::Target(0), Indestructible),
                ),
            ]),
        )
}
