use crate::helpers::*;
use crate::ids::LIVE_LONG_AND_PROSPER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Live Long and Prosper: This spell can't be countered.
// Double your life total. Draw cards equal to the number of cards in your hand. You have no maximum hand size until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIVE_LONG_AND_PROSPER, "Live Long and Prosper", "{5}{W}{U}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 701.10d / 119.5: the player gains or loses the life
                // that makes their life total twice what it is.
                Effect::SetLifeTotal {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::LifeOf(PlayerRef::Controller)), 2),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: count(ObjectFilter::card_in_hand().you_own()),
                },
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                    Ability::Static(StaticAbility::NoMaximumHandSize),
                ]))),
            ]),
        )
}
