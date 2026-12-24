use crate::helpers::*;
use crate::ids::DWARVEN_MINE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Dwarven Mine: ({T}: Add {R}.)
// This land enters tapped unless you control three or more other Mountains.
// When this land enters untapped, create a 1/1 red Dwarf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::land(DWARVEN_MINE, "Dwarven Mine")
        .with_subtypes(&["Mountain"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().subtype("Mountain").other(),
            3,
        )))
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(
            // Rule 603.2: "enters untapped" is part of the trigger event, not
            // an intervening "if" (603.4): tapping it in response changes nothing.
            Ability::triggered(
                Trigger::enters(ObjectFilter::attached_self().tapped(false)),
                vec![],
                Effect::create_tokens(token("eld", token_ids::DWARF_1_1_RED), 1),
            )
            .with_text("When this land enters untapped, create a 1/1 red Dwarf creature token."),
        )
}
