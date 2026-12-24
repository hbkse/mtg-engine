use crate::helpers::*;
use crate::ids::VENOM_DEADLY_DEVOURER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venom, Deadly Devourer: Vigilance, menace
// {3}: Exile target creature card from a graveyard. When you do, put X +1/+1 counters on target Symbiote, where X is the exiled card's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENOM_DEADLY_DEVOURER,
        "Venom, Deadly Devourer",
        "{2}{B}{G}",
        &["Symbiote", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("exiled"),
                        n: 1,
                    },
                    // Rule 603.12: "when you do".
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::permanent().subtype("Symbiote"),
                        )],
                        effect: Box::new(Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Quantity {
                                of: Objects::named("exiled"),
                                what: Quantity::Toughness,
                            },
                        }),
                    },
                ),
            ]),
        )
        .with_text("{3}: Exile target creature card from a graveyard. When you do, put X +1/+1 counters on target Symbiote, where X is the exiled card's toughness."),
    )
}
