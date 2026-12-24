use crate::helpers::*;
use crate::ids::BLOODLINE_PRETENDER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Bloodline Pretender: Changeling
// As this creature enters, choose a creature type.
// Whenever another creature you control of the chosen type enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLINE_PRETENDER,
        "Bloodline Pretender",
        "{3}",
        &["Shapeshifter"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Changeling])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().chosen_type()),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever another creature you control of the chosen type enters, put a +1/+1 counter on this creature."),
    )
}
