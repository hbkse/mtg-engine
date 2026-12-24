use crate::helpers::*;
use crate::ids::MAXIMUM_CARNAGE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::ObjectFilter;

// Maximum Carnage: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Until your next turn, each creature attacks each combat if able and attacks a player other than you if able.
// II — Add {R}{R}{R}.
// III — This Saga deals 5 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::saga(MAXIMUM_CARNAGE, "Maximum Carnage", "{4}{R}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                // Rule 611.2a: a player-granted pair of combat requirements
                // lasting until your next turn.
                Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                        Ability::Static(StaticAbility::Restriction {
                            filter: ObjectFilter::creature(),
                            restriction: Restriction::AttacksEachCombatIfAble,
                        }),
                        Ability::Static(StaticAbility::Restriction {
                            filter: ObjectFilter::creature(),
                            restriction: Restriction::AttacksPlayerIfAble(Who::Opponent),
                        }),
                    ]))),
            )
            .with_text("I — Until your next turn, each creature attacks each combat if able and attacks a player other than you if able."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::produce(ManaProduce::Fixed(vec![Red, Red, Red])),
            )
            .with_text("II — Add {R}{R}{R}."),
        )
        .with_ability(
            Ability::chapter(&[3], vec![], damage_each_opponent(5))
                .with_text("III — This Saga deals 5 damage to each opponent."),
        )
}
