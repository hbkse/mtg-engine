use crate::helpers::*;
use crate::ids::ZEVLOR_ELTUREL_EXILE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Zevlor, Elturel Exile: Haste
// {2}, {T}: When you next cast an instant or sorcery spell that targets only a single opponent or a single permanent an opponent controls this turn, for each other opponent, choose that player or a permanent they control, copy that spell, and the copy targets the chosen player or permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZEVLOR_ELTUREL_EXILE,
        "Zevlor, Elturel Exile",
        "{1}{U}{B}{R}",
        &["Tiefling", "Warrior"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            // Rules 603.7b-c.
            Effect::Delayed {
                at: DelayedAt::YouNextCast(instant_or_sorcery_spell().any_of(vec![
                    ObjectFilter::spell().targets_only_player(ControllerFilter::Opponent),
                    ObjectFilter::spell().targets_only(ObjectFilter::permanent().opponent_controls()),
                ])),
                // "For each other opponent, choose that player or a permanent
                // they control, copy that spell, ...": in a two-player game
                // (102.2) the targeted opponent, or the controller of the
                // targeted permanent, is the only one, so there is no other
                // opponent and nothing to choose or copy.
                effect: Box::new(Effect::seq(vec![])),
                targets: vec![],
                this_turn: true,
            },
        )
        .with_text("{2}, {T}: When you next cast an instant or sorcery spell that targets only a single opponent or a single permanent an opponent controls this turn, for each other opponent, choose that player or a permanent they control, copy that spell, and the copy targets the chosen player or permanent."),
    )
}
