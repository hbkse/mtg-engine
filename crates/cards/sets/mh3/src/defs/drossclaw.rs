use crate::helpers::*;
use crate::ids::DROSSCLAW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Drossclaw: Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)
// Equipped creature gets +1/+1.
// Whenever equipped creature attacks, each opponent loses 1 life.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DROSSCLAW, "Drossclaw", "{1}{B}")
        .with_subtypes(&["Equipment"])
        .with_ability(living_weapon())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text("Whenever equipped creature attacks, each opponent loses 1 life."),
        )
        .with_ability(Ability::equip("{2}"))
}
