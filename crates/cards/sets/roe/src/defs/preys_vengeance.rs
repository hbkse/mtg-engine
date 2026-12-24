use crate::ids::PREYS_VENGEANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prey's Vengeance: Target creature gets +2/+2 until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PREYS_VENGEANCE, "Prey's Vengeance", "{G}")
        .with_keywords(&[Keyword::Rebound])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
}
