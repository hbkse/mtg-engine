use crate::helpers::*;
use crate::ids::FISHING_POLE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Fishing Pole: Equipped creature has "{1}, {T}, Tap Fishing Pole: Put a bait counter on Fishing Pole." Whenever equipped creature becomes untapped, remove a bait counter from this Equipment. If you do, create a 1/1 blue Fish creature token. Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FISHING_POLE, "Fishing Pole", "{1}", "{2}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    Cost::tap_matching(ObjectFilter::permanent().granting_source(), 1),
                ],
                vec![],
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::permanent().granting_source()),
                    counter: named("bait"),
                    count: Amount::Fixed(1),
                },
            )),
        }))
        .with_ability(Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached()),
            vec![],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("bait")),
                    },
                    n: 1,
                },
                Effect::seq(vec![
                    Effect::RemoveCounters {
                        from: Objects::This,
                        counter: named("bait"),
                        count: Amount::Fixed(1),
                    },
                    Effect::create_tokens(
                        token("fdn", token_ids::FISH_1_1_BLUE),
                        1,
                    ),
                ]),
            ),
        ).with_text("Whenever equipped creature becomes untapped, remove a bait counter from this Equipment. If you do, create a 1/1 blue Fish creature token."))
}
