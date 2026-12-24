use crate::helpers::*;
use crate::ids::AURORA_EIDOLON;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aurora Eidolon: {W}, Sacrifice this creature: Prevent the next 3 damage that would be dealt to any target this turn.
// Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AURORA_EIDOLON,
        "Aurora Eidolon",
        "{3}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
        )
        .with_text("{W}, Sacrifice this creature: Prevent the next 3 damage that would be dealt to any target this turn."),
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
