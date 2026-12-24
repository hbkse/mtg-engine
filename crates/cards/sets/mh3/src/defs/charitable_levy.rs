use crate::helpers::*;
use crate::ids::CHARITABLE_LEVY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Charitable Levy: Noncreature spells cost {1} more to cast.
// Whenever a player casts a noncreature spell, put a collection counter on this enchantment. Then if there are three or more collection counters on it, sacrifice it. If you do, draw a card, then you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHARITABLE_LEVY, "Charitable Levy", "{1}{W}")
        .with_ability(Ability::Static(StaticAbility::CostIncrease {
            spells: noncreature_spell(),
            amount: 1,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::Any, noncreature_spell()),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, named("collection"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(named("collection")),
                            },
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::sacrifice(Objects::This),
                            // Rule 701.21a: only its controller could have
                            // (ruling).
                            Effect::when(
                                Condition::YouSacrificedThisWay,
                                Effect::seq(vec![
                                    Effect::draw(1),
                                    Effect::Optional {
                                        effect: Box::new(Effect::search_library(
                                            ObjectFilter::card_in_library().subtype("Plains"),
                                            1,
                                            CardDestination::BattlefieldTapped,
                                        )),
                                    },
                                ]),
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever a player casts a noncreature spell, put a collection counter on this enchantment. Then if there are three or more collection counters on it, sacrifice it. If you do, draw a card, then you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle."),
        )
}
