use crate::helpers::*;
use crate::ids::AERIE_WORSHIPPERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aerie Worshippers: Inspired — Whenever this creature becomes untapped, you may pay {2}{U}. If you do, create a 2/2 blue Bird enchantment creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERIE_WORSHIPPERS,
        "Aerie Worshippers",
        "{3}{U}",
        &["Human", "Cleric"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("bng", token_ids::BIRD_2_2_BLUE_ENCHANTMENT_FLYING),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may pay {2}{U}. If you do, create a 2/2 blue Bird enchantment creature token with flying."),
    )
}
