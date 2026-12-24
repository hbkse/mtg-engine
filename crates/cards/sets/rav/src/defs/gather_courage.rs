use crate::ids::GATHER_COURAGE;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gather Courage: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GATHER_COURAGE, "Gather Courage", "{G}")
        .with_keywords(&[Convoke])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 2, 2))
}
