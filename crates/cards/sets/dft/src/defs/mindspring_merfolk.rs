use crate::helpers::*;
use crate::ids::MINDSPRING_MERFOLK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Mindspring Merfolk: Exhaust — {X}{U}{U}, {T}: Draw X cards. Put a +1/+1 counter on each Merfolk creature you control. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDSPRING_MERFOLK,
        "Mindspring Merfolk",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::exhaust(
            vec![Cost::Mana(cost("{X}{U}{U}")), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::creature().subtype("Merfolk").you_control(),
                    ),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
            false,
        )
        .with_text("Exhaust — {X}{U}{U}, {T}: Draw X cards. Put a +1/+1 counter on each Merfolk creature you control."),
    )
}
