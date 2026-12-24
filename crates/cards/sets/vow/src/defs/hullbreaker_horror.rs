use crate::ids::HULLBREAKER_HORROR;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hullbreaker Horror: Flash
// This spell can't be countered.
// Whenever you cast a spell, choose up to one —
// • Return target spell you don't control to its owner's hand.
// • Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HULLBREAKER_HORROR,
        "Hullbreaker Horror",
        "{5}{U}{U}",
        &["Kraken", "Horror"],
        7,
        8,
    )
    .with_keywords(&[Flash])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::triggered_modal(
            Trigger::casts(Who::You, ObjectFilter::spell()),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::spell().opponent_controls(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().not_type(mtg_engine_core::card::CardType::Land),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
            false,
        )
        .choosing_up_to()
        .with_text("Whenever you cast a spell, choose up to one —"),
    )
}
