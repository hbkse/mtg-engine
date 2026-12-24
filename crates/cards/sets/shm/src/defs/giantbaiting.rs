use crate::helpers::*;
use crate::ids::GIANTBAITING;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Giantbaiting: Create a 4/4 red and green Giant Warrior creature token with haste. Exile it at the beginning of the next end step.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GIANTBAITING, "Giantbaiting", "{2}{R/G}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("shm", token_ids::GIANT_WARRIOR_4_4_RED_GREEN), 1)
                    .named("created"),
                // Rule 603.7c: the token created, fixed now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_ability(Ability::conspire())
}
