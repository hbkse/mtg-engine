use crate::helpers::*;
use crate::ids::ELEPHANT_GRASS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Elephant Grass: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Black creatures can't attack you.
// Nonblack creatures can't attack you unless their controller pays {2} for each creature they control that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELEPHANT_GRASS, "Elephant Grass", "{G}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().color(Color::Black),
            restriction: Restriction::cant_attack_player(Who::You),
        }))
        .with_ability(Ability::Static(StaticAbility::cost_to_attack(
            ObjectFilter::creature().not_color(Color::Black),
            Who::You,
            cost("{2}"),
        )))
}
