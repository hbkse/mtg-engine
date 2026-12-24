use crate::ids::ARTFUL_MANEUVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Artful Maneuver: Target creature gets +2/+2 until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARTFUL_MANEUVER, "Artful Maneuver", "{1}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
}
