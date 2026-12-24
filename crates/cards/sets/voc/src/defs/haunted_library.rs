use crate::helpers::*;
use crate::ids::HAUNTED_LIBRARY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Haunted Library: Whenever a creature an opponent controls dies, you may pay {1}. If you do, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HAUNTED_LIBRARY, "Haunted Library", "{1}{W}").with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().opponent_controls()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: mana_to_pay("{1}"),
                then: Some(Box::new(Effect::create_tokens(
                    token("voc", token_ids::SPIRIT_1_1_WHITE_FLYING),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature an opponent controls dies, you may pay {1}. If you do, create a 1/1 white Spirit creature token with flying."),
    )
}
