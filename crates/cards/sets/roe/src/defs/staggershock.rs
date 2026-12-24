use crate::ids::STAGGERSHOCK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Staggershock: Staggershock deals 2 damage to any target.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(STAGGERSHOCK, "Staggershock", "{2}{R}")
        .with_keywords(&[Keyword::Rebound])
        .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0))
}
