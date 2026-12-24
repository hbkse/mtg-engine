use crate::helpers::*;
use crate::ids::IMPOSSIBLE_CHOICE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Impossible Choice: Choose one —
// • Surgical Separation — Destroy target creature. Its controller creates two 1/1 red Officer creature tokens.
// • Remain Fused — You draw two cards and each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IMPOSSIBLE_CHOICE, "Impossible Choice", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::create_tokens_for(
                    PlayerRef::ControllerOfTarget(0),
                    token("trk", token_ids::OFFICER),
                    Amount::Fixed(2),
                ),
            ]),
        ),
        (
            vec![],
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::EachPlayer)]),
        ),
    ])
}
