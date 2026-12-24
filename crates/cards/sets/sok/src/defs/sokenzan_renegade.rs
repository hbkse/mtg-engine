use crate::helpers::*;
use crate::ids::SOKENZAN_RENEGADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ControllerFilter;
use mtg_engine_core::target::ObjectFilter;

// Sokenzan Renegade: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// At the beginning of your upkeep, if a player has more cards in hand than each other player, the player who has the most cards in hand gains control of this creature.
pub fn card() -> CardDefinition {
    let more = |a: ObjectFilter, b: ObjectFilter| Condition::AmountAtLeast {
        amount: Amount::Minus(Box::new(count(a)), Box::new(count(b))),
        n: 1,
    };
    let mine = || ObjectFilter::card_in_hand().you_own();
    let theirs = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent);
    CardDefinition::creature(SOKENZAN_RENEGADE, "Sokenzan Renegade", "{2}{R}", &["Ogre", "Samurai", "Mercenary"], 3, 3)
.with_ability(Ability::bushido(1))
.with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::Any(vec![more(mine(), theirs()), more(theirs(), mine())]), vec![], Effect::if_else(more(theirs(), mine()),
    Effect::GainControl { what: Objects::This, player: PlayerRef::EachOpponent, until_end_of_turn: false },
    Effect::when(more(mine(), theirs()), Effect::GainControl { what: Objects::This, player: PlayerRef::Controller, until_end_of_turn: false }))).with_text("At the beginning of your upkeep, if a player has more cards in hand than each other player, the player who has the most cards in hand gains control of this creature."))
}
