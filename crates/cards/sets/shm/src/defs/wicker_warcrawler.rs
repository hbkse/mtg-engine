use crate::ids::WICKER_WARCRAWLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Wicker Warcrawler: Whenever this creature attacks or blocks, put a -1/-1 counter on it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WICKER_WARCRAWLER,
        "Wicker Warcrawler",
        "{5}",
        &["Scarecrow"],
        6,
        6,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            // Rule 511.2: at the beginning of the end of combat step.
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            ),
        )
        .with_text(
            "Whenever this creature attacks or blocks, put a -1/-1 counter on it at end of combat.",
        ),
    )
}
