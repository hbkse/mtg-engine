use crate::helpers::*;
use crate::ids::WILHELT_THE_ROTCLEAVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Wilhelt, the Rotcleaver: Whenever another Zombie you control dies, if it didn't have decayed, create a 2/2 black Zombie creature token with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
// At the beginning of your end step, you may sacrifice a Zombie. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILHELT_THE_ROTCLEAVER,
        "Wilhelt, the Rotcleaver",
        "{2}{U}{B}",
        &["Zombie", "Warrior"],
        3,
        3,
    )
    .legendary()
    // Rules 603.4 / 603.10a: what it had as it last existed can't change
    // between the trigger and its resolution.
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Zombie")
                    .you_control()
                    .other()
                    .without_keyword(Keyword::Decayed),
            ),
            vec![],
            Effect::create_tokens(token("mic", token_ids::ZOMBIE_2_2_BLACK_DECAYED), 1),
        )
        .with_text("Whenever another Zombie you control dies, if it didn't have decayed, create a 2/2 black Zombie creature token with decayed."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().subtype("Zombie").you_control(),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may sacrifice a Zombie. If you do, draw a card."),
    )
}
