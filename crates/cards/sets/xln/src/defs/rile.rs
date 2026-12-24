use crate::helpers::*;
use crate::ids::RILE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rile: Rile deals 1 damage to target creature you control. That creature gains trample until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RILE, "Rile", "{R}").spell(
        vec![TargetSpec::object(creatures_you_control())],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
            Effect::draw(1),
        ]),
    )
}
