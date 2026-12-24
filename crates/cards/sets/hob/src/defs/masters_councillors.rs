use crate::helpers::*;
use crate::ids::MASTERS_COUNCILLORS;
use mtg_engine_core::ability::Keyword::Vigilance;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Master's Councillors: Vigilance
// This creature gets +2/+0 for each graveyard with seven or more cards in it.
// Whenever you draw your second card each turn, target player mills three cards. (They put the top three cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    // Rule 404.1: each player has a graveyard.
    let full_graveyards = Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().controlled_by_that_player()),
            n: 7,
        }),
    };
    CardDefinition::creature(
        MASTERS_COUNCILLORS,
        "Master's Councillors",
        "{1}{U}",
        &["Human", "Advisor"],
        1,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Scaled(Box::new(full_graveyards), 2),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text(
            "Whenever you draw your second card each turn, target player mills three cards.",
        ),
    )
}
