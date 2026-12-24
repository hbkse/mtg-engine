use crate::ids::KORVOLD_GLEEFUL_GLUTTON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Korvold, Gleeful Glutton: This spell costs {1} less to cast for each card type among permanents you've sacrificed this turn.
// Flying, trample, haste
// Whenever Korvold deals combat damage to a player, put X +1/+1 counters on Korvold and draw X cards, where X is the number of permanent types among cards in your graveyard.
pub fn card() -> CardDefinition {
    // Rule 110.4: artifact, battle, creature, enchantment, land and
    // planeswalker.
    let permanent_types = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::card_in_graveyard().you_control()),
        what: Aggregate::DistinctPermanentTypes,
    };
    CardDefinition::creature(
        KORVOLD_GLEEFUL_GLUTTON,
        "Korvold, Gleeful Glutton",
        "{5}{B}{R}{G}",
        &["Dragon", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(Amount::CardTypesAmongEvents {
        event: EventFilter::new(EventKind::Sacrificed).by(Who::You),
        window: Window::ThisTurn,
    }))
    .with_keywords(&[Flying, Trample, Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: permanent_types(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: permanent_types(),
                },
            ]),
        )
        .with_text("Whenever Korvold deals combat damage to a player, put X +1/+1 counters on Korvold and draw X cards, where X is the number of permanent types among cards in your graveyard."),
    )
}
