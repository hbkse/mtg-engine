use crate::helpers::*;
use crate::ids::ULTRON_UNLIMITED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};

// Ultron, Unlimited: Flying
// Whenever Ultron attacks, he connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// Whenever a creature you control connives, you may pay {1}. If you do, create a 2/2 colorless Robot Villain artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTRON_UNLIMITED,
        "Ultron, Unlimited",
        "{1}{U}{B}",
        &["Robot", "Villain"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_attacks(Effect::connive()).with_text("Whenever Ultron attacks, he connives."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Connived).object(creatures_you_control())),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("msc", token_ids::ROBOT_VILLAIN),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control connives, you may pay {1}. If you do, create a 2/2 colorless Robot Villain artifact creature token."),
    )
}
