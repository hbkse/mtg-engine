use crate::ids::DISTORTION_STRIKE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Distortion Strike: Target creature gets +1/+0 until end of turn and can't be blocked this turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISTORTION_STRIKE, "Distortion Strike", "{U}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
}
