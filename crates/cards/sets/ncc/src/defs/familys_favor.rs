use crate::helpers::*;
use crate::ids::FAMILYS_FAVOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Family's Favor: Whenever you attack, put a shield counter on target attacking creature. Until end of turn, it gains "Whenever this creature deals combat damage to a player, remove a shield counter from it. If you do, draw a card." (If a creature with a shield counter on it would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    let draws = Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        // Ruling: not optional, and nothing is drawn if the shield counter
        // is gone by then.
        Effect::seq(vec![
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::shield(),
                count: Amount::Fixed(1),
            }
            .named("removed"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("removed"),
                    n: 1,
                },
                Effect::draw(1),
            ),
        ]),
    )
    .with_text("Whenever this creature deals combat damage to a player, remove a shield counter from it. If you do, draw a card.");
    CardDefinition::enchantment(FAMILYS_FAVOR, "Family's Favor", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                put_counters(Objects::Target(0), CounterKind::shield(), 1),
                Effect::gain_ability(Objects::Target(0), draws),
            ]),
        )
        .with_text("Whenever you attack, put a shield counter on target attacking creature. Until end of turn, it gains \"Whenever this creature deals combat damage to a player, remove a shield counter from it. If you do, draw a card.\""),
    )
}
