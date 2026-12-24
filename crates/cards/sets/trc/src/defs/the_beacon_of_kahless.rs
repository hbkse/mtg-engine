use crate::helpers::*;
use crate::ids::THE_BEACON_OF_KAHLESS;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};

// The Beacon of Kahless: {T}: Add one mana of any color.
// Battlefront — {T}: Choose a color. Add an amount of mana of that color equal to the number of opponents you attacked this turn.
pub fn card() -> CardDefinition {
    // Rule 508.1b: the player, not a planeswalker or battle.
    let opponents_you_attacked = Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::attacked(Who::You)
                .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::artifact(THE_BEACON_OF_KAHLESS, "The Beacon of Kahless", "{2}{R}")
        .legendary()
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: opponents_you_attacked,
            },
        )))
}
