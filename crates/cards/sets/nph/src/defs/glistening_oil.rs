use crate::helpers::*;
use crate::ids::GLISTENING_OIL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glistening Oil: Enchant creature
// Enchanted creature has infect.
// At the beginning of your upkeep, put a -1/-1 counter on enchanted creature.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GLISTENING_OIL,
        "Glistening Oil",
        "{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Infect))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            put_counters(Objects::Attached, CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("At the beginning of your upkeep, put a -1/-1 counter on enchanted creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    )
}
