use crate::ids::AERIAL_BOOST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Aerial Boost: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Target creature gets +2/+2 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AERIAL_BOOST, "Aerial Boost", "{1}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 2, 2),
                Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            ]),
        )
}
