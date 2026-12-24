use crate::ids::WESTGATE_REGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Westgate Regent: Flying
// Ward—Discard a card. (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player discards a card.)
// Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WESTGATE_REGENT, "Westgate Regent", "{3}{B}{B}", &["Vampire"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::ward_with(
            ResolutionCost::Discard { count: 1 },
            "Discard a card.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, put that many +1/+1 counters on it."),
        )
}
