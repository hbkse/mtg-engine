use crate::helpers::*;
use crate::ids::HORNSWOGGLE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Hornswoggle: Counter target creature spell. You create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(HORNSWOGGLE, "Hornswoggle", "{2}{U}").spell(
        vec![TargetSpec::creature_spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::create_tokens(token("rix", token_ids::TREASURE), 1),
        ]),
    )
}
