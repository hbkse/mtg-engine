use crate::helpers::*;
use crate::ids::WAYSPEAKER_BODYGUARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wayspeaker Bodyguard: When this creature enters, return target nonland permanent card with mana value 2 or less from your graveyard to your hand.
// Flurry — Whenever you cast your second spell each turn, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYSPEAKER_BODYGUARD,
        "Wayspeaker Bodyguard",
        "{3}{W}",
        &["Orc", "Monk"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                nonland_permanent_card_in_your_graveyard().max_mana_value(2),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target nonland permanent card with mana value 2 or less from your graveyard to your hand."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![TargetSpec::object(opponents_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, tap target creature an opponent controls."),
    )
}
