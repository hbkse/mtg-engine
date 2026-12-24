use crate::helpers::*;
use crate::ids::SANDSTORM_EIDOLON;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sandstorm Eidolon: {R}, Sacrifice this creature: Target creature can't block this turn.
// Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTORM_EIDOLON,
        "Sandstorm Eidolon",
        "{3}{R}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{R}, Sacrifice this creature: Target creature can't block this turn."),
    )
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::casts(Who::You, ObjectFilter::spell().multicolored()),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::This)),
            },
        )
        .with_text("Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand."),
    )
}
