use crate::helpers::*;
use crate::ids::DESCENT_INTO_AVERNUS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Descent into Avernus: At the beginning of your upkeep, put two descent counters on this enchantment. Then each player creates X Treasure tokens and this enchantment deals X damage to each player, where X is the number of descent counters on this enchantment.
pub fn card() -> CardDefinition {
    let descent = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("descent")),
    };
    CardDefinition::enchantment(DESCENT_INTO_AVERNUS, "Descent into Avernus", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("descent"), 2),
                Effect::create_tokens_for(
                    PlayerRef::EachPlayer,
                    token("clb", token_ids::TREASURE),
                    descent(),
                ),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachPlayer),
                    amount: descent(),
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, put two descent counters on this enchantment. Then each player creates X Treasure tokens and this enchantment deals X damage to each player, where X is the number of descent counters on this enchantment."),
    )
}
