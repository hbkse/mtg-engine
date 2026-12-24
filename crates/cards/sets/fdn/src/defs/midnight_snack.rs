use crate::helpers::*;
use crate::ids::MIDNIGHT_SNACK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Midnight Snack: Raid — At the beginning of your end step, if you attacked this turn, create a Food token. {2}{B}, Sacrifice this enchantment: Target opponent loses X life, where X is the amount of life you gained this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIDNIGHT_SNACK, "Midnight Snack", "{2}{B}")
        .with_ability(Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_attacked_this_turn(),
            vec![],
            Effect::create_tokens(token("fdn", token_ids::FOOD), 1),
        ).with_text("Raid — At the beginning of your end step, if you attacked this turn, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"))
        .with_ability(Ability::activated(
            vec![mana("{2}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::life_gained_this_turn(),
            },
        ).with_text("{2}{B}, Sacrifice this enchantment: Target opponent loses X life, where X is the amount of life you gained this turn."))
}
