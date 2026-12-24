use crate::ids::PACKS_FAVOR;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Pack's Favor: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PACKS_FAVOR, "Pack's Favor", "{2}{G}")
        .with_keywords(&[Convoke])
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 3))
}
