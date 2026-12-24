use crate::ids::BELLE_OF_THE_BRAWL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Belle of the Brawl: Menace
// Whenever this creature attacks, other Knights you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLE_OF_THE_BRAWL,
        "Belle of the Brawl",
        "{2}{B}",
        &["Human", "Knight"],
        3,
        2,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    ObjectFilter::permanent()
                        .subtype("Knight")
                        .you_control()
                        .other(),
                ),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever this creature attacks, other Knights you control get +1/+0 until end of turn."),
    )
}
