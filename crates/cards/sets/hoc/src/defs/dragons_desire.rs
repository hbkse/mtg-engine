use crate::helpers::*;
use crate::ids::DRAGONS_DESIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Dragon's Desire: Add {R} for each artifact your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRAGONS_DESIRE, "Dragon's Desire", "{2}{R}{R}").spell(
        vec![],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Red],
            count: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            ),
        }),
    )
}
