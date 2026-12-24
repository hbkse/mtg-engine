use crate::helpers::*;
use crate::ids::LETHAL_SCHEME;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lethal Scheme: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Destroy target creature or planeswalker. Each creature that convoked this spell connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LETHAL_SCHEME, "Lethal Scheme", "{2}{B}{B}")
        .with_keywords(&[Keyword::Convoke])
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 701.50b: one that left the battlefield connives too.
                Effect::connive_objects(Objects::ConvokedThis),
            ]),
        )
}
