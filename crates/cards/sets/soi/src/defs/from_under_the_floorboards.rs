use crate::helpers::*;
use crate::ids::FROM_UNDER_THE_FLOORBOARDS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// From Under the Floorboards: Madness {X}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
// Create three tapped 2/2 black Zombie creature tokens and you gain 3 life. If this spell's madness cost was paid, instead create X of those tokens and you gain X life.
pub fn card() -> CardDefinition {
    let tokens = |n: Amount| Effect::CreateTokens {
        player: PlayerRef::Controller,
        token: Box::new(token("soi", token_ids::ZOMBIE_2_2_BLACK)),
        count: n,
        tapped: true,
        counters: vec![],
        attached_to: None,
    };
    let gain = |n: Amount| Effect::GainLife {
        player: PlayerRef::Controller,
        amount: n,
    };
    CardDefinition::sorcery(
        FROM_UNDER_THE_FLOORBOARDS,
        "From Under the Floorboards",
        "{3}{B}{B}",
    )
    .with_ability(Ability::madness("{X}{B}{B}"))
    .spell(
        vec![],
        Effect::if_else(
            Condition::AlternativeCostPaid(AlternativeCost::Madness),
            Effect::seq(vec![tokens(Amount::X), gain(Amount::X)]),
            Effect::seq(vec![tokens(Amount::Fixed(3)), gain(Amount::Fixed(3))]),
        ),
    )
}
