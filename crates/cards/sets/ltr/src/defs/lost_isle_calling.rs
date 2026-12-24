use crate::helpers::*;
use crate::ids::LOST_ISLE_CALLING;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};

// Lost Isle Calling: Whenever you scry, put a verse counter on this enchantment.
// {4}{U}{U}, Exile this enchantment: Draw a card for each verse counter on this enchantment. If it had seven or more verse counters on it, take an extra turn after this one. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LOST_ISLE_CALLING, "Lost Isle Calling", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::scries(Who::You),
                vec![],
                put_counters(Objects::This, named("verse"), 1),
            )
            .with_text("Whenever you scry, put a verse counter on this enchantment."),
        )
        .with_ability(
            // Rule 608.2h: its counters are those it last had on the battlefield.
            Ability::activated_sorcery(
                vec![mana("{4}{U}{U}"), Cost::ExileThis],
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: counters_on_this(named("verse")),
                    },
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: counters_on_this(named("verse")),
                            n: 7,
                        },
                        Effect::ExtraTurn {
                            player: PlayerRef::Controller,
                            rules: vec![],
                        },
                    ),
                ]),
            )
            .with_text("{4}{U}{U}, Exile this enchantment: Draw a card for each verse counter on this enchantment. If it had seven or more verse counters on it, take an extra turn after this one. Activate only as a sorcery."),
        )
}
