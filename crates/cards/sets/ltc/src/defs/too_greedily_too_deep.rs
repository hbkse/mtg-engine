use crate::ids::TOO_GREEDILY_TOO_DEEP;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Too Greedily, Too Deep: Put target creature card from a graveyard onto the battlefield under your control. That creature deals damage equal to its power to each other creature.
pub fn card() -> CardDefinition {
    let it = || Objects::named("it");
    CardDefinition::sorcery(TOO_GREEDILY_TOO_DEEP, "Too Greedily, Too Deep", "{5}{B}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
        )],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::Target(0)).named("it"),
            // A permanent that isn't a creature has no power (rule 208.3).
            Effect::when(
                Condition::Matches {
                    what: it(),
                    filter: ObjectFilter::creature(),
                },
                Effect::DealDamage {
                    from: it(),
                    to: DamageTo::Each(ObjectFilter::creature().other_than(it())),
                    amount: Amount::Quantity {
                        of: it(),
                        what: Quantity::Power,
                    },
                },
            ),
        ]),
    )
}
