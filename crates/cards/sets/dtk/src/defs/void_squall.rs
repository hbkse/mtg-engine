use crate::helpers::*;
use crate::ids::VOID_SQUALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Void Squall: Return target nonland permanent to its owner's hand.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOID_SQUALL, "Void Squall", "{4}{U}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
