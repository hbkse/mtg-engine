use crate::helpers::*;
use crate::ids::SCOUT_FOR_SURVIVORS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{TargetSpec, Together};

// Scout for Survivors: Return up to three target creature cards with total mana value 3 or less from your graveyard to the battlefield. Put a +1/+1 counter on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUT_FOR_SURVIVORS, "Scout for Survivors", "{2}{W}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard())
                .up_to(Amount::Fixed(3))
                .together(Together::TotalManaValueAtMost(Amount::Fixed(3))),
        ],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::EachTarget,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("entered"),
            // The counters are put on after they've entered.
            Effect::PutCounters {
                on: Objects::named("entered"),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
