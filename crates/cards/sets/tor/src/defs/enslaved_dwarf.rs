use crate::helpers::*;
use crate::ids::ENSLAVED_DWARF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Enslaved Dwarf: {R}, Sacrifice this creature: Target black creature gets +1/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENSLAVED_DWARF, "Enslaved Dwarf", "{R}", &["Dwarf"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{R}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::creature().color(Color::Black))], pump_and_grant(0, 1, 0, Keyword::FirstStrike)).with_text("{R}, Sacrifice this creature: Target black creature gets +1/+0 and gains first strike until end of turn."))
}
