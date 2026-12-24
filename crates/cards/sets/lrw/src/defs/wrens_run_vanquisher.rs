use crate::helpers::*;
use crate::ids::WRENS_RUN_VANQUISHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wren's Run Vanquisher: As an additional cost to cast this spell, reveal an Elf card from your hand or pay {3}.
// Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRENS_RUN_VANQUISHER,
        "Wren's Run Vanquisher",
        "{1}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
        Cost::RevealFromHand(ObjectFilter::card_in_hand().subtype("Elf")),
        mana("{3}"),
    ])))
    .with_keywords(&[Keyword::Deathtouch])
}
