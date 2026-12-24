use crate::helpers::*;
use crate::ids::HEROIC_FEAST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heroic Feast: When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever you gain life, choose up to that many target creatures you control. Put a +1/+1 counter on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEROIC_FEAST, "Heroic Feast", "{2}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("msh", token_ids::FOOD), 1))
                .with_text("When this enchantment enters, create a Food token."),
        )
        .with_ability(
            // Rule 601.2c (by 603.3d): the number of targets is the life
            // gained.
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![TargetSpec::creature()
                    .you_control()
                    .up_to(Amount::EventAmount)],
                plus_one_counter_on(Objects::EachTarget),
            )
            .with_text("Whenever you gain life, choose up to that many target creatures you control. Put a +1/+1 counter on each of them."),
        )
}
