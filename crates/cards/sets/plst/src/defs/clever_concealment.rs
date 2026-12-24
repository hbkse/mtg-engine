use crate::helpers::*;
use crate::ids::CLEVER_CONCEALMENT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Clever Concealment: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Any number of target nonland permanents you control phase out. (Treat them and anything attached to them as though they don't exist until your next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CLEVER_CONCEALMENT, "Clever Concealment", "{2}{W}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::object(nonland_permanent().you_control()).any_number()],
            Effect::phase_out(Objects::EachTarget),
        )
}
