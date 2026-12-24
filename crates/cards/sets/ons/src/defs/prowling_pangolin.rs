use crate::helpers::*;
use crate::ids::PROWLING_PANGOLIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Prowling Pangolin: When this creature enters, any player may sacrifice two creatures of their choice. If a player does, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLING_PANGOLIN,
        "Prowling Pangolin",
        "{3}{B}{B}",
        &["Pangolin", "Beast"],
        6,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::AnyPlayerMayPay {
            cost: ResolutionCost::SacrificeSeveral {
                filter: ObjectFilter::creature(),
                count: 2,
            },
            then: Some(Box::new(Effect::sacrifice(Objects::This))),
            otherwise: None,
        })
        .with_text("When this creature enters, any player may sacrifice two creatures of their choice. If a player does, sacrifice this creature."),
    )
}
