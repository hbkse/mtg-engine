use crate::helpers::*;
use crate::ids::STORMBREATH_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Stormbreath Dragon: Flying, haste, protection from white
// {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// When this creature becomes monstrous, it deals damage to each opponent equal to the number of cards in that player's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORMBREATH_DRAGON, "Stormbreath Dragon", "{3}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(Ability::ProtectionFrom(
            mtg_engine_core::target::ObjectFilter::in_zone(
                mtg_engine_core::target::FilterZone::Any,
            )
            .color(Color::White),
        ))
        .with_ability(Ability::monstrosity(3, "{5}{R}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monstrous(ObjectFilter::attached_self()),
                vec![],
                // Two-player exactness: the one opponent's hand, counted as it resolves.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent)),
                },
            )
            .with_text("When this creature becomes monstrous, it deals damage to each opponent equal to the number of cards in that player's hand."),
        )
}
