use crate::helpers::*;
use crate::ids::CORROSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Corrosion: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your upkeep, put a rust counter on each artifact target opponent controls. Then destroy each artifact with mana value less than or equal to the number of rust counters on it. Artifacts destroyed this way can't be regenerated.
// When this enchantment leaves the battlefield, remove all rust counters from all permanents.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CORROSION, "Corrosion", "{1}{B}{R}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::PutCounters {
                        on: Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .controlled_by_target(0),
                        ),
                        counter: named("rust"),
                        count: Amount::Fixed(1),
                    },
                    Effect::destroy_no_regeneration(Objects::Matching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .amount_for_it_at_least(
                                Amount::Minus(
                                    Box::new(Amount::Quantity {
                                        of: Objects::Affected,
                                        what: Quantity::Counters(named("rust")),
                                    }),
                                    Box::new(Amount::Quantity {
                                        of: Objects::Affected,
                                        what: Quantity::ManaValue,
                                    }),
                                ),
                                0,
                            ),
                    )),
                ]),
            )
            .with_text("At the beginning of your upkeep, put a rust counter on each artifact target opponent controls. Then destroy each artifact with mana value less than or equal to the number of rust counters on it. Artifacts destroyed this way can't be regenerated."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![],
                Effect::ForEachObject {
                    what: Objects::Matching(ObjectFilter::permanent().with_counter(named("rust"))),
                    effect: Box::new(Effect::RemoveCounters {
                        from: Objects::Affected,
                        counter: named("rust"),
                        count: Amount::Quantity {
                            of: Objects::Affected,
                            what: Quantity::Counters(named("rust")),
                        },
                    }),
                },
            )
            .with_text("When this enchantment leaves the battlefield, remove all rust counters from all permanents."),
        )
}
