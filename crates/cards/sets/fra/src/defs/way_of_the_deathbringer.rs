use crate::helpers::*;
use crate::ids::WAY_OF_THE_DEATHBRINGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Way of the Deathbringer: When Way of the Deathbringer enters, empower Jace 5. (Put five loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.") Planeswalkers you control have "[−2]: You may sacrifice a creature. If you do, create a 4/4 green Beast creature token with trample."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        WAY_OF_THE_DEATHBRINGER,
        "Way of the Deathbringer",
        "{2}{B}",
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::empower_jace(5))
            .with_text("When Way of the Deathbringer enters, empower Jace 5."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: planeswalkers_you_control(),
        ability: Box::new(
            Ability::loyalty(
                -2,
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().you_control(),
                    },
                    then: Some(Box::new(Effect::create_tokens(token("fra", token_ids::BEAST_4_4_GREEN_TRAMPLE), 1))),
                    otherwise: None,
                },
            )
            .with_text("[−2]: You may sacrifice a creature. If you do, create a 4/4 green Beast creature token with trample."),
        ),
    }))
}
