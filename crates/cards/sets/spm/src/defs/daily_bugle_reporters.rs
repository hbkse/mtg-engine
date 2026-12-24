use crate::helpers::*;
use crate::ids::DAILY_BUGLE_REPORTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Daily Bugle Reporters: When this creature enters, choose one —
// • Puff Piece — Put a +1/+1 counter on each of up to two target creatures.
// • Investigative Journalism — Return target creature card with mana value 2 or less from your graveyard to your hand.
// (Puff Piece and Investigative Journalism are mode names, rule 700.2h.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAILY_BUGLE_REPORTERS,
        "Daily Bugle Reporters",
        "{3}{W}",
        &["Human", "Citizen"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                    plus_one_counter(Objects::EachTarget),
                ),
                (
                    vec![TargetSpec::object(
                        creature_card_in_your_graveyard().max_mana_value(2),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Puff Piece — Put a +1/+1 counter on each of up to two target creatures.\n• Investigative Journalism — Return target creature card with mana value 2 or less from your graveyard to your hand."),
    )
}
