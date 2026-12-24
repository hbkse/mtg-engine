use crate::helpers::*;
use crate::ids::NORNS_DECREE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Norn's Decree: Whenever one or more creatures an opponent controls deal combat damage to you, that opponent gets a poison counter.
// Whenever a player attacks, if one or more players being attacked are poisoned, the attacking player draws a card.
pub fn card() -> CardDefinition {
    let a_player_being_attacked_is_poisoned = Condition::ForAnyPlayer {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::All(vec![
            Condition::AmountAtLeast {
                amount: Amount::poison_counters(PlayerRef::ThatPlayer),
                n: 1,
            },
            one_exists(ObjectFilter::creature().attacking_player(ControllerFilter::ThatPlayer)),
        ])),
    };
    CardDefinition::enchantment(NORNS_DECREE, "Norn's Decree", "{2}{W}")
.with_ability(Ability::triggered(
    Trigger::OneOrMore(
        EventFilter::player_dealt_damage(Who::You, Some(true)).source(ObjectFilter::creature().opponent_controls()),
    ),
    vec![],
    Effect::poison_counters(PlayerRef::EachOpponent, 1),
).with_text("Whenever one or more creatures an opponent controls deal combat damage to you, that opponent gets a poison counter."))
.with_ability(Ability::triggered_if(
    Trigger::attack(Who::Any, 1),
    a_player_being_attacked_is_poisoned,
    vec![],
    // Rule 508.1: the attacking player is the active player.
    Effect::DrawCards { player: PlayerRef::ActivePlayer, count: Amount::Fixed(1) },
).with_text("Whenever a player attacks, if one or more players being attacked are poisoned, the attacking player draws a card."))
}
