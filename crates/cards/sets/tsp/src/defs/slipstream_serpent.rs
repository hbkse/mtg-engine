use crate::helpers::*;
use crate::ids::SLIPSTREAM_SERPENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{Restriction, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Slipstream Serpent: This creature can't attack unless defending player controls an Island.
// When you control no Islands, sacrifice this creature.
// Morph {5}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIPSTREAM_SERPENT,
        "Slipstream Serpent",
        "{7}{U}",
        &["Serpent"],
        6,
        6,
    )
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
    .with_ability(
        // Rule 603.8: a state trigger.
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: count(ObjectFilter::permanent().subtype("Island").you_control()),
                n: 1,
            }))),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no Islands, sacrifice this creature."),
    )
    .with_ability(Ability::morph("{5}{U}"))
}
