use crate::ids::THOUGHT_LASH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Thought Lash: Cumulative upkeep—Exile the top card of your library. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When a player doesn't pay this enchantment's cumulative upkeep, that player exiles all cards from their library.
// Exile the top card of your library: Prevent the next 1 damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(THOUGHT_LASH, "Thought Lash", "{2}{U}{U}")
        .with_ability(Ability::cumulative_upkeep_with(
            ResolutionCost::Perform {
                effect: Box::new(Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })),
                // Rule 118.3: a card for each age counter.
                payable: Some(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::Aggregate {
                            over: Objects::Matching(ObjectFilter::card_in_library().you_control()),
                            what: Aggregate::Count,
                        }),
                        Box::new(Amount::age_counters()),
                    ),
                    n: 0,
                }),
            },
            "Cumulative upkeep—Exile the top card of your library.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::CumulativeUpkeepUnpaid)
                        .object(ObjectFilter::attached_self()),
                ),
                vec![],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_library().controlled_by(ControllerFilter::TriggeringPlayer),
                )),
            )
            .with_text("When a player doesn't pay this enchantment's cumulative upkeep, that player exiles all cards from their library."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::ExileTopOfLibrary(1)],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .next(Amount::Fixed(1))
                    .effect(),
            )
            .with_text("Exile the top card of your library: Prevent the next 1 damage that would be dealt to you this turn."),
        )
}
