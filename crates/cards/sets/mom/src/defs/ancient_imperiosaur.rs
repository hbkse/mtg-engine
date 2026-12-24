use crate::ids::ANCIENT_IMPERIOSAUR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ancient Imperiosaur: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Trample, ward {2}
// This creature enters with two +1/+1 counters on it for each creature that convoked it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_IMPERIOSAUR,
        "Ancient Imperiosaur",
        "{5}{G}{G}",
        &["Dinosaur"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Convoke, Keyword::Trample])
    .with_ability(Ability::ward("{2}", 0))
    // Rules 614.1c / 702.51c: the creatures that convoked the spell it was
    // (400.7d).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::CreaturesThatConvokedIt,
            }),
            2,
        ),
        condition: None,
    }))
}
