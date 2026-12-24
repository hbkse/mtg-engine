use crate::helpers::*;
use crate::ids::CANONIZED_IN_BLOOD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Canonized in Blood: At the beginning of your end step, if you descended this turn, put a +1/+1 counter on target creature you control. (You descended if a permanent card was put into your graveyard from anywhere.)
// {5}{B}{B}, Sacrifice this enchantment: Create a 4/3 white and black Vampire Demon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CANONIZED_IN_BLOOD, "Canonized in Blood", "{1}{B}")
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::descended_this_turn(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("At the beginning of your end step, if you descended this turn, put a +1/+1 counter on target creature you control."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}{B}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("lci", token_ids::VAMPIRE_DEMON), 1),
            )
            .with_text("{5}{B}{B}, Sacrifice this enchantment: Create a 4/3 white and black Vampire Demon creature token with flying."),
        )
}
