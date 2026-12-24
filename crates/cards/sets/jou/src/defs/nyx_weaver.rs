use crate::helpers::*;
use crate::ids::NYX_WEAVER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Nyx Weaver: Reach
// At the beginning of your upkeep, mill two cards. (Put the top two cards of your library into your graveyard.)
// {1}{B}{G}, Exile this creature: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NYX_WEAVER, "Nyx Weaver", "{1}{B}{G}", &["Spider"], 2, 3)
        .also_type(CardType::Enchantment)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("At the beginning of your upkeep, mill two cards. (Put the top two cards of your library into your graveyard.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{G}"), Cost::ExileThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{1}{B}{G}, Exile this creature: Return target card from your graveyard to your hand."),
        )
}
