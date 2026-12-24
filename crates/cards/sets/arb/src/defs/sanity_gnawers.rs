use crate::ids::SANITY_GNAWERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sanity Gnawers: When this creature enters, target player discards a card at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANITY_GNAWERS,
        "Sanity Gnawers",
        "{1}{B}{R}",
        &["Rat"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::DiscardAtRandom {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When this creature enters, target player discards a card at random."),
    )
}
