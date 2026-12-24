use crate::helpers::*;
use crate::ids::EMRAKUL_THE_WORLD_ANEW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emrakul, the World Anew: When you cast this spell, gain control of all creatures target player controls.
// Flying, protection from spells and from permanents that were cast this turn
// When Emrakul leaves the battlefield, sacrifice all creatures you control.
// Madness—Pay six {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMRAKUL_THE_WORLD_ANEW,
        "Emrakul, the World Anew",
        "{12}",
        &["Eldrazi"],
        12,
        12,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::player()],
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                player: PlayerRef::Controller,
                until_end_of_turn: false,
            },
        )
        .with_text(
            "When you cast this spell, gain control of all creatures target player controls.",
        ),
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(ObjectFilter::spell()))
    // A spell leaves the stack in the turn it was cast, so a permanent
    // that was cast this turn is one that was cast and entered this turn.
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::permanent()
            .was_cast()
            .entered_zone_this_turn(),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::sacrifice(Objects::Matching(creatures_you_control())),
        )
        .with_text("When Emrakul leaves the battlefield, sacrifice all creatures you control."),
    )
    .with_ability(Ability::madness("{C}{C}{C}{C}{C}{C}"))
}
