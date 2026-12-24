use crate::ids::EAGER_CONSTRUCT;
use mtg_engine_core::card::CardDefinition;

// Eager Construct: When this creature enters, each player may scry 1. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)
// Rule 701.22c: the players scry in APNAP order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAGER_CONSTRUCT,
        "Eager Construct",
        "{2}",
        &["Construct"],
        2,
        2,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_ability(
        mtg_engine_core::ability::Ability::when_enters(
            mtg_engine_core::effect::Effect::EachPlayerMay {
                players: mtg_engine_core::effect::PlayerRef::EachPlayer,
                effect: Box::new(mtg_engine_core::effect::Effect::ForEachPlayer {
                    players: mtg_engine_core::effect::PlayerRef::EachWhoDoes,
                    effect: Box::new(mtg_engine_core::effect::Effect::scry(1)),
                }),
            },
        )
        .with_text("When this creature enters, each player may scry 1."),
    )
}
