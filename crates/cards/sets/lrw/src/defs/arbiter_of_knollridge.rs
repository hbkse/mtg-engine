use crate::ids::ARBITER_OF_KNOLLRIDGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Arbiter of Knollridge: Vigilance
// When this creature enters, each player's life total becomes the highest life total among all players.
pub fn card() -> CardDefinition {
    // The highest of the two life totals, as the negated lowest of the
    // negated totals (two-player exactness).
    let neg = |p: PlayerRef| Amount::Scaled(Box::new(Amount::LifeOf(p)), -1);
    let highest = Amount::Scaled(
        Box::new(Amount::Min(vec![
            neg(PlayerRef::Controller),
            neg(PlayerRef::EachOpponent),
        ])),
        -1,
    );
    CardDefinition::creature(
        ARBITER_OF_KNOLLRIDGE,
        "Arbiter of Knollridge",
        "{6}{W}",
        &["Giant", "Wizard"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            // Rule 119.5: each gains or loses the difference.
            effect: Box::new(Effect::SetLifeTotal {
                player: PlayerRef::ThatPlayer,
                amount: highest,
            }),
        })
        .with_text("When this creature enters, each player's life total becomes the highest life total among all players."),
    )
}
