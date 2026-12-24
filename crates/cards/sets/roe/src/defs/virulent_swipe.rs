use crate::ids::VIRULENT_SWIPE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Virulent Swipe: Target creature gets +2/+0 and gains deathtouch until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIRULENT_SWIPE, "Virulent Swipe", "{B}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            ]),
        )
}
