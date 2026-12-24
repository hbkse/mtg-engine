use crate::helpers::*;
use crate::ids::BARDS_COMPANY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Bard's Company: You may cast this spell as though it had flash if you control a Human.
// Other creatures you control get +1/+1.
// Whenever this creature enters or attacks, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARDS_COMPANY,
        "Bard's Company",
        "{2}{W}{U}",
        &["Human", "Citizen"],
        2,
        3,
    )
    .with_ability(Ability::FlashIf(control_at_least(
        ObjectFilter::permanent().subtype("Human"),
        1,
    )))
    .with_ability(Ability::anthem(creatures_you_control().other(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::recruit(),
        )
        .with_text("Whenever this creature enters or attacks, recruit."),
    )
}
