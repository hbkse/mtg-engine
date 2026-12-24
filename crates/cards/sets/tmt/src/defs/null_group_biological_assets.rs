use crate::helpers::*;
use crate::ids::NULL_GROUP_BIOLOGICAL_ASSETS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Null Group Biological Assets: During your turn, this creature has first strike.
// Whenever this creature attacks, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULL_GROUP_BIOLOGICAL_ASSETS,
        "Null Group Biological Assets",
        "{2}{R}",
        &["Mutant", "Mercenary"],
        3,
        1,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text(
            "Whenever this creature attacks, you may discard a card. If you do, draw a card.",
        ),
    )
}
