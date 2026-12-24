use crate::helpers::{card_types_in_your_graveyard, delirium, self_static};
use crate::ids::WINTER_MISANTHROPIC_GUIDE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ControllerFilter;

// Winter, Misanthropic Guide: Ward {2}
// At the beginning of your upkeep, each player draws two cards.
// Delirium — As long as there are four or more card types among cards in your graveyard, each opponent's maximum hand size is equal to seven minus the number of those card types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINTER_MISANTHROPIC_GUIDE,
        "Winter, Misanthropic Guide",
        "{1}{B}{R}{G}",
        &["Human", "Warlock"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of your upkeep, each player draws two cards."),
    )
    // Rules 402.2 / 613.10: the number computed for Winter's controller.
    .with_ability(self_static(
        delirium(),
        StaticAbility::ForPlayers {
            players: ControllerFilter::Opponent,
            ability: Box::new(StaticAbility::MaximumHandSize(Amount::Minus(
                Box::new(Amount::Fixed(7)),
                Box::new(card_types_in_your_graveyard()),
            ))),
        },
    ))
}
