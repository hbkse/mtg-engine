use crate::helpers::*;
use crate::ids::SATYR_NYX_SMITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Satyr Nyx-Smith: Haste
// Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do, create a 3/1 red Elemental enchantment creature token with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATYR_NYX_SMITH,
        "Satyr Nyx-Smith",
        "{2}{R}",
        &["Satyr", "Shaman"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("bng", token_ids::ELEMENTAL_3_1_RED_ENCHANTMENT)
                        .with_keywords(&[Keyword::Haste]),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may pay {2}{R}. If you do, create a 3/1 red Elemental enchantment creature token with haste."),
    )
}
