use crate::ids::COLLECTIVE_NIGHTMARE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Collective Nightmare: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Target creature gets -3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COLLECTIVE_NIGHTMARE, "Collective Nightmare", "{2}{B}")
        .with_keywords(&[Keyword::Convoke])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, -3, -3))
}
