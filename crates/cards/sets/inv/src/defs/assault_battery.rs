use crate::helpers::*;
use crate::ids::ASSAULT_BATTERY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Assault // Battery
// Assault ({R}, Sorcery): Assault deals 2 damage to any target.
// Battery ({3}{G}, Sorcery): Create a 3/3 green Elephant creature token.
pub fn card() -> CardDefinition {
    let id = ASSAULT_BATTERY;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Assault", "{R}")
            .spell(vec![TargetSpec::any_target()], Effect::damage(2, 0)),
        CardDefinition::sorcery(id, "Battery", "{3}{G}").spell(
            vec![],
            Effect::create_tokens(token("tsb", token_ids::ELEPHANT_3_3_GREEN), 1),
        ),
    )
}
