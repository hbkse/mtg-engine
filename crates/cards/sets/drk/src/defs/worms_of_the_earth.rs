use crate::ids::WORMS_OF_THE_EARTH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Worms of the Earth: Players can't play lands.
// Lands can't enter the battlefield.
// At the beginning of each upkeep, any player may sacrifice two lands of their choice or have this enchantment deal 5 damage to that player. If a player does either, destroy this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WORMS_OF_THE_EARTH, "Worms of the Earth", "{2}{B}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::cant_play_lands(Who::Any)))
        .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
        )))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::OneOf(vec![
                            ResolutionCost::SacrificeSeveral {
                                filter: ObjectFilter::permanent()
                                    .with_type(CardType::Land)
                                    .you_control(),
                                count: 2,
                            },
                            ResolutionCost::Perform {
                                effect: Box::new(Effect::damage(5, PlayerRef::ThatPlayer)),
                                payable: None,
                            },
                        ]),
                        then: Some(Box::new(Effect::Destroy(Objects::This))),
                        otherwise: None,
                    }),
                },
            )
            .with_text("At the beginning of each upkeep, any player may sacrifice two lands of their choice or have this enchantment deal 5 damage to that player. If a player does either, destroy this enchantment."),
        )
}
