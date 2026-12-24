use crate::helpers::*;
use crate::ids::SANCTUARY_WARDEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sanctuary Warden: Flying
// This creature enters with two shield counters on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// Whenever this creature enters or attacks, you may remove a counter from a creature or planeswalker you control. If you do, draw a card and create a 1/1 green and white Citizen creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANCTUARY_WARDEN,
        "Sanctuary Warden",
        "{4}{W}{W}",
        &["Angel", "Soldier"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::shield(),
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        creature_or_planeswalker()
                            .you_control()
                            .with_any_counter(),
                        1,
                    ).named("chosen"),
                    Effect::RemoveCountersOfAnyKind {
                        from: Objects::named("chosen"),
                        count: Amount::Fixed(1),
                    }.named("counters"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("counters"),
                            n: 1,
                        },
                        Effect::seq(vec![
                            Effect::draw(1),
                            Effect::create_tokens(
                                token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                                1,
                            ),
                        ]),
                    ),
                ])),
            },
        )
        .with_text("Whenever this creature enters or attacks, you may remove a counter from a creature or planeswalker you control. If you do, draw a card and create a 1/1 green and white Citizen creature token."),
    )
}
