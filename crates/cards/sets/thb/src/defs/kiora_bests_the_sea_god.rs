use crate::helpers::*;
use crate::ids::KIORA_BESTS_THE_SEA_GOD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kiora Bests the Sea God: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create an 8/8 blue Kraken creature token with hexproof.
// II — Tap all nonland permanents target opponent controls. They don't untap during their controller's next untap step.
// III — Gain control of target permanent an opponent controls. Untap it.
pub fn card() -> CardDefinition {
    let theirs = || Objects::Matching(nonland_permanent().controlled_by_target(0));
    CardDefinition::saga(KIORA_BESTS_THE_SEA_GOD, "Kiora Bests the Sea God", "{5}{U}{U}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("thb", token_ids::KRAKEN_8_8_BLUE_HEXPROOF), 1),
            )
            .with_text("I — Create an 8/8 blue Kraken creature token with hexproof."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    Effect::Tap(theirs()),
                    Effect::doesnt_untap_during_next_untap_step(theirs(), Some(PlayerRef::Target(0))),
                ]),
            )
            .with_text("II — Tap all nonland permanents target opponent controls. They don't untap during their controller's next untap step."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(ObjectFilter::permanent().opponent_controls())],
                Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                    Effect::Untap(Objects::Target(0)),
                ]),
            )
            .with_text("III — Gain control of target permanent an opponent controls. Untap it."),
        )
}
