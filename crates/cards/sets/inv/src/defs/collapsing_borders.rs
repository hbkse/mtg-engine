use crate::ids::COLLAPSING_BORDERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Collapsing Borders: Domain — At the beginning of each player's upkeep, that player gains 1 life for each basic land type among lands they control. Then this enchantment deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COLLAPSING_BORDERS, "Collapsing Borders", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Triggering,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .triggering_player_controls(),
                        ),
                        what: Aggregate::BasicLandTypes,
                    },
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(3),
                },
            ]),
        )
        .with_text("Domain — At the beginning of each player's upkeep, that player gains 1 life for each basic land type among lands they control. Then this enchantment deals 3 damage to that player."),
    )
}
