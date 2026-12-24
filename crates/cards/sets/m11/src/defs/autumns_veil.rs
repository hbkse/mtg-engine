use crate::helpers::*;
use crate::ids::AUTUMNS_VEIL;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color::{Black, Blue};
use mtg_engine_core::target::ObjectFilter;

// Autumn's Veil: Spells you control can't be countered by blue or black spells this turn, and creatures you control can't be the targets of blue or black spells this turn.
pub fn card() -> CardDefinition {
    let blue_or_black = ObjectFilter::spell().color(Blue).color(Black);
    // Rule 611.2c: these change the rules, so they also cover spells and
    // creatures that come later this turn.
    CardDefinition::instant(AUTUMNS_VEIL, "Autumn's Veil", "{G}").spell(
        vec![],
        Effect::grant_player_abilities(vec![
            Ability::Static(StaticAbility::cant_be_countered_by(
                ObjectFilter::spell().you_control(),
                blue_or_black.clone(),
            )),
            Ability::Static(StaticAbility::CantBeTargeted {
                filter: creatures_you_control(),
                spells: Some(blue_or_black),
                abilities: None,
            }),
        ]),
    )
}
