use crate::helpers::*;
use crate::ids::CABARETTI_CHARM;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cabaretti Charm: Choose one —
// • Cabaretti Charm deals damage equal to the number of creatures you control to target creature or planeswalker.
// • Creatures you control get +1/+1 and gain trample until end of turn.
// • Create two 1/1 green and white Citizen creature tokens.
pub fn card() -> CardDefinition {
    let team = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(CABARETTI_CHARM, "Cabaretti Charm", "{R}{G}{W}").modal(vec![
        (
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(creatures_you_control()),
            },
        ),
        (
            vec![],
            Effect::seq(vec![
                pump_team(1, 1),
                Effect::gain_keyword(team(), Keyword::Trample),
            ]),
        ),
        (
            vec![],
            Effect::create_tokens(token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN), 2),
        ),
    ])
}
