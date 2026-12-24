use crate::ids::BOROS_CHARM;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boros Charm: Choose one — 4 damage to target player or planeswalker; or permanents you control gain indestructible until end of turn; or target creature gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOROS_CHARM, "Boros Charm", "{R}{W}").modal(vec![
        (
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(4, 0),
        ),
        (
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::permanent().you_control()),
                Indestructible,
            ),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), DoubleStrike),
        ),
    ])
}
