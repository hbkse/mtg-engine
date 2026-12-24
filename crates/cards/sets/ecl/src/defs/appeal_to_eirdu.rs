use crate::ids::APPEAL_TO_EIRDU;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Appeal to Eirdu: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// One or two target creatures each get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(APPEAL_TO_EIRDU, "Appeal to Eirdu", "{3}{W}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(1),
            },
        )
}
