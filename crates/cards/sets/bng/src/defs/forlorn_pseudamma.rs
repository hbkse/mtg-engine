use crate::helpers::*;
use crate::ids::FORLORN_PSEUDAMMA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Forlorn Pseudamma: Intimidate
// Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2 black Zombie enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORLORN_PSEUDAMMA,
        "Forlorn Pseudamma",
        "{3}{B}",
        &["Zombie"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Intimidate])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("bng", token_ids::ZOMBIE_2_2_BLACK_ENCHANTMENT),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Inspired — Whenever this creature becomes untapped, you may pay {2}{B}. If you do, create a 2/2 black Zombie enchantment creature token."),
    )
}
