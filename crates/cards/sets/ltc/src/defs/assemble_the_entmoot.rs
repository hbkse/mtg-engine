use crate::helpers::*;
use crate::ids::ASSEMBLE_THE_ENTMOOT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Assemble the Entmoot: Creatures you control have reach.
// Sacrifice this enchantment: Create three tapped X/X green Treefolk creature tokens, where X is the amount of life you gained this turn. Put a reach counter on each of them.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ASSEMBLE_THE_ENTMOOT, "Assemble the Entmoot", "{3}{G}")
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Reach))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::sized_tokens(
                        token("ltc", token_ids::TREEFOLK_X_X_GREEN),
                        Amount::Fixed(3),
                        Amount::life_gained_this_turn(),
                    )
                    .tapped()
                    .named("created"),
                    put_counters(Objects::named("created"), named("reach"), 1),
                ]),
            )
            .with_text("Sacrifice this enchantment: Create three tapped X/X green Treefolk creature tokens, where X is the amount of life you gained this turn. Put a reach counter on each of them."),
        )
}
