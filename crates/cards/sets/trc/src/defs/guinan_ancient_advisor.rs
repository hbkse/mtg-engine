use crate::helpers::*;
use crate::ids::GUINAN_ANCIENT_ADVISOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Guinan, Ancient Advisor: {1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn. If you put two or more +1/+1 counters on creatures this way, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUINAN_ANCIENT_ADVISOR,
        "Guinan, Ancient Advisor",
        "{2}{W}",
        &["El-Aurian", "Advisor"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Matching(
                    creatures_you_control().entered_zone_this_turn(),
                ))
                .named("counters"),
                // The counters actually put, however many creatures got them.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("counters"),
                        n: 2,
                    },
                    Effect::draw(1),
                ),
            ]),
        )
        .with_text("{1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn. If you put two or more +1/+1 counters on creatures this way, draw a card."),
    )
}
