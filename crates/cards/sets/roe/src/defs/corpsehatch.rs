use crate::helpers::*;
use crate::ids::CORPSEHATCH;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Corpsehatch: Destroy target nonblack creature. Create two 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CORPSEHATCH, "Corpsehatch", "{3}{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("roe", token_ids::ELDRAZI_SPAWN), 2),
        ]),
    )
}
