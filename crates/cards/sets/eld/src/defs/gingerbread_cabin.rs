use crate::helpers::*;
use crate::ids::GINGERBREAD_CABIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Green;
use mtg_engine_core::target::ObjectFilter;

// Gingerbread Cabin: ({T}: Add {G}.)
// This land enters tapped unless you control three or more other Forests.
// When this land enters untapped, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::land(GINGERBREAD_CABIN, "Gingerbread Cabin")
        .with_subtypes(&["Forest"])
        .with_ability(enters_tapped_unless(control_at_least(
            ObjectFilter::permanent().subtype("Forest").other(),
            3,
        )))
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(
            // Rule 603.2: "enters untapped" is part of the trigger event, not
            // an intervening "if" (603.4): tapping it in response changes nothing.
            Ability::triggered(
                Trigger::enters(ObjectFilter::attached_self().tapped(false)),
                vec![],
                Effect::create_tokens(token("eld", token_ids::FOOD), 1),
            )
            .with_text("When this land enters untapped, create a Food token."),
        )
}
