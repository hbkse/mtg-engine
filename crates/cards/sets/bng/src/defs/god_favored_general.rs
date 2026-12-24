use crate::helpers::*;
use crate::ids::GOD_FAVORED_GENERAL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// God-Favored General: Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two 1/1 white Soldier enchantment creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOD_FAVORED_GENERAL,
        "God-Favored General",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{W}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("bng", token_ids::SOLDIER_1_1_WHITE_ENCHANTMENT),
                    2,
                ))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may pay {2}{W}. If you do, create two 1/1 white Soldier enchantment creature tokens."),
    )
}
