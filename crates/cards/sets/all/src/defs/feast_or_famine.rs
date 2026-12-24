use crate::helpers::*;
use crate::ids::FEAST_OR_FAMINE;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feast or Famine: Choose one —
// • Create a 2/2 black Zombie creature token.
// • Destroy target nonartifact, nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FEAST_OR_FAMINE, "Feast or Famine", "{3}{B}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("m10", token_ids::ZOMBIE_2_2_BLACK), 1),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_type(CardType::Artifact)
                    .not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        ),
    ])
}
