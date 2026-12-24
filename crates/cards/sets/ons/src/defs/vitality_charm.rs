use crate::helpers::*;
use crate::ids::VITALITY_CHARM;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vitality Charm: Choose one —
// • Create a 1/1 green Insect creature token.
// • Target creature gets +1/+1 and gains trample until end of turn.
// • Regenerate target Beast.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VITALITY_CHARM, "Vitality Charm", "{G}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("ons", token_ids::INSECT_1_1_GREEN), 1),
        ),
        (
            vec![TargetSpec::creature()],
            pump_and_grant(Objects::Target(0), 1, 1, Keyword::Trample),
        ),
        (
            vec![TargetSpec::object(of_type("Beast"))],
            Effect::regenerate(Objects::Target(0)),
        ),
    ])
}
