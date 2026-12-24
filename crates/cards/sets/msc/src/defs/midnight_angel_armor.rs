use crate::helpers::*;
use crate::ids::MIDNIGHT_ANGEL_ARMOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Midnight Angel Armor: When this Equipment enters, create a 1/1 white Soldier creature token, then attach this Equipment to it.
// Equipped creature gets +3/+3 and has flying and vigilance.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        MIDNIGHT_ANGEL_ARMOR,
        "Midnight Angel Armor",
        "{3}{W}{W}",
        "{3}",
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("msc", token_ids::SOLDIER_1_1_WHITE), 1).named("created"),
            Effect::Attach {
                what: Objects::This,
                to: Objects::named("created"),
            },
        ]))
        .with_text("When this Equipment enters, create a 1/1 white Soldier creature token, then attach this Equipment to it."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
