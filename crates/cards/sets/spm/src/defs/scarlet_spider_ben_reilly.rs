use crate::ids::SCARLET_SPIDER_BEN_REILLY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Scarlet Spider, Ben Reilly: Web-slinging {R}{G} (You may cast this spell for {R}{G} if you also return a tapped creature you control to its owner's hand.)
// Trample
// Sensational Save — If Scarlet Spider was cast using web-slinging, he enters with X +1/+1 counters on him, where X is the mana value of the returned creature.
// (Sensational Save is an ability word, rule 207.2c.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARLET_SPIDER_BEN_REILLY,
        "Scarlet Spider, Ben Reilly",
        "{1}{R}{G}",
        &["Spider", "Human", "Hero"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::web_slinging("{R}{G}"))
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::ReturnedForCost,
            what: Quantity::ManaValue,
        },
        condition: Some(Condition::AlternativeCostPaid(AlternativeCost::WebSlinging)),
    }))
}
