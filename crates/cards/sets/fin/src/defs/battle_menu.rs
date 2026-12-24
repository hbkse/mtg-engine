use crate::helpers::*;
use crate::ids::BATTLE_MENU;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Battle Menu: Choose one —
// • Attack — Create a 2/2 white Knight creature token.
// • Ability — Target creature gets +0/+4 until end of turn.
// • Magic — Destroy target creature with power 4 or greater.
// • Item — You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BATTLE_MENU, "Battle Menu", "{1}{W}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("fin", token_ids::KNIGHT_2_2_WHITE), 1),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, 0, 4)),
        (
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![], Effect::gain_life(4)),
    ])
}
