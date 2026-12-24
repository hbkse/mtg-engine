use crate::helpers::*;
use crate::ids::VRASKA_THE_UNSEEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vraska the Unseen: +1: Until your next turn, whenever a creature deals combat damage to Vraska, destroy that creature.
// −3: Destroy target nonland permanent.
// −7: Create three 1/1 black Assassin creature tokens with "Whenever this token deals combat damage to a player, that player loses the game."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VRASKA_THE_UNSEEN,
        "Vraska the Unseen",
        "{3}{B}{G}",
        "Vraska",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 603.7b: a delayed triggered ability with a stated
            // duration; the creature is the source of the damage.
            Effect::Delayed {
                at: DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::creature())
                        .object(ObjectFilter::attached_self())
                        .with(EventPredicate::Combat(true)),
                ))),
                effect: Box::new(Effect::Destroy(Objects::TriggeringOther)),
                targets: vec![],
                this_turn: false,
            },
        )
        .with_text("+1: Until your next turn, whenever a creature deals combat damage to Vraska, destroy that creature."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(nonland_permanent())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target nonland permanent."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::create_tokens(
                token(
                    "rtr",
                    token_ids::ASSASSIN_1_1_BLACK_WHENEVER_THIS_CREATURE_DEALS,
                ),
                3,
            ),
        )
        .with_text("−7: Create three 1/1 black Assassin creature tokens with \"Whenever this token deals combat damage to a player, that player loses the game.\""),
    )
}
