use crate::helpers::*;
use crate::ids::ZOO_ESCAPEES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Zoo Escapees: When this creature leaves the battlefield, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZOO_ESCAPEES,
        "Zoo Escapees",
        "{1}{G}",
        &["Boar", "Rhino"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        )
        .with_text("When this creature leaves the battlefield, create a Mutagen token."),
    )
}
