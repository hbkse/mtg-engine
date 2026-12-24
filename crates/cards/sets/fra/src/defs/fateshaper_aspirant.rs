use crate::helpers::*;
use crate::ids::FATESHAPER_ASPIRANT;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fateshaper Aspirant: When this creature enters, choose one —
// • Return target legendary card from your graveyard to your hand.
// • Put a +1/+1 counter on target creature. It gains vigilance and indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FATESHAPER_ASPIRANT,
        "Fateshaper Aspirant",
        "{4}{W}",
        &["Rhino", "Cleric"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .supertype(Supertype::Legendary)
                            .you_control(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        plus_one_counter(Objects::Target(0)),
                        Effect::gain_keyword(Objects::Target(0), Vigilance),
                        Effect::gain_keyword(Objects::Target(0), Indestructible),
                    ]),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Return target legendary card from your graveyard to your hand.\n• Put a +1/+1 counter on target creature. It gains vigilance and indestructible until end of turn."),
    )
}
