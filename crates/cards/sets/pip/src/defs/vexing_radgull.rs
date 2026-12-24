use crate::ids::VEXING_RADGULL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Vexing Radgull: Flying
// Whenever this creature deals combat damage to a player, that player gets two rad counters if they don't have any rad counters. Otherwise, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEXING_RADGULL, "Vexing Radgull", "{1}{U}", &["Bird", "Mutant"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::if_else(
                    Condition::AmountEquals {
                        amount: Amount::rad_counters(PlayerRef::Triggering),
                        n: 0,
                    },
                    Effect::rad_counters(PlayerRef::Triggering, 2),
                    Effect::Proliferate,
                ),
            )
            .with_text("Whenever this creature deals combat damage to a player, that player gets two rad counters if they don't have any rad counters. Otherwise, proliferate."),
        )
}
