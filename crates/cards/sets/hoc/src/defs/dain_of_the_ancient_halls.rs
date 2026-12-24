use crate::helpers::*;
use crate::ids::DAIN_OF_THE_ANCIENT_HALLS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dáin of the Ancient Halls: Vigilance, haste
// Whenever Dáin attacks, he deals damage equal to the number of Dwarves you control to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAIN_OF_THE_ANCIENT_HALLS,
        "Dáin of the Ancient Halls",
        "{3}{R}{W}",
        &["Dwarf", "Noble"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: count(ObjectFilter::permanent().subtype("Dwarf").you_control()),
            },
        )
        .with_text("Whenever Dáin attacks, he deals damage equal to the number of Dwarves you control to each opponent."),
    )
}
