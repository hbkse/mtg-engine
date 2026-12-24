use crate::helpers::*;
use crate::ids::SYLVAN_SCAVENGING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sylvan Scavenging: At the beginning of your end step, choose one — Put a +1/+1 counter on target creature you control; or create a 3/3 green Raccoon creature token if you control a creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SYLVAN_SCAVENGING, "Sylvan Scavenging", "{1}{G}{G}")
        .with_ability(Ability::triggered_modal(
            Trigger::your_end_step(),
            None,
            vec![
                (vec![TargetSpec::creature().you_control()], plus_counter(0)),
                (
                    vec![],
                    Effect::when(
                        ferocious(),
                        Effect::create_tokens(
                            token("fdn", token_ids::RACCOON),
                            1,
                        ),
                    ),
                ),
            ],
            false,
        ).with_text("At the beginning of your end step, choose one —\n• Put a +1/+1 counter on target creature you control.\n• Create a 3/3 green Raccoon creature token if you control a creature with power 4 or greater."))
}
