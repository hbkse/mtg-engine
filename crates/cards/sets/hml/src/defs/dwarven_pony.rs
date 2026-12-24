use crate::helpers::*;
use crate::ids::DWARVEN_PONY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Pony: {1}{R}, {T}: Target Dwarf creature gains mountainwalk until end of turn. (It can't be blocked as long as defending player controls a Mountain.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_PONY, "Dwarven Pony", "{R}", &["Horse"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().subtype("Dwarf"),
            )],
            Effect::gain_ability(Objects::Target(0), Ability::landwalk_of_type("Mountain")),
        )
        .with_text("{1}{R}, {T}: Target Dwarf creature gains mountainwalk until end of turn."),
    )
}
