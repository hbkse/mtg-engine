use crate::helpers::*;
use crate::ids::PHERES_BAND_RAIDERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Pheres-Band Raiders: Inspired — Whenever this creature becomes untapped, you may pay {2}{G}. If you do, create a 3/3 green Centaur enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHERES_BAND_RAIDERS,
        "Pheres-Band Raiders",
        "{5}{G}",
        &["Centaur", "Warrior"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{G}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("bng", token_ids::CENTAUR_3_3_GREEN_ENCHANTMENT),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may pay {2}{G}. If you do, create a 3/3 green Centaur enchantment creature token."),
    )
}
