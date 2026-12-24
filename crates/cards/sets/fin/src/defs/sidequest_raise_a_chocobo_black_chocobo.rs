use crate::helpers::*;
use crate::ids::SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sidequest: Raise a Chocobo: When this enchantment enters, create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets +1/+0 until end of turn."
// At the beginning of your first main phase, if you control four or more Birds, transform this enchantment.
// // Black Chocobo: When this permanent transforms into Black Chocobo, search your library for a land card, put it onto the battlefield tapped, then shuffle.
// Landfall — Whenever a land you control enters, Birds you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let birds = || ObjectFilter::permanent().subtype("Bird");
    CardDefinition::enchantment(
        SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO,
        "Sidequest: Raise a Chocobo",
        "{1}{G}",
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("fin", token_ids::BIRD_2_2_GREEN),
            1,
        ))
        .with_text("When this enchantment enters, create a 2/2 green Bird creature token with \"Whenever a land you control enters, this token gets +1/+0 until end of turn.\""),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            control_at_least(birds(), 4),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your first main phase, if you control four or more Birds, transform this enchantment."),
    )
    .with_back_face(
        CardDefinition::creature(
            SIDEQUEST_RAISE_A_CHOCOBO_BLACK_CHOCOBO,
            "Black Chocobo",
            "",
            &["Bird"],
            2,
            2,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![],
                Effect::ChooseCards {
                    chooser: mtg_engine_core::effect::PlayerRef::Controller,
                    from: mtg_engine_core::effect::CardSource::Library,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: mtg_engine_core::effect::RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            )
            .with_text("When this permanent transforms into Black Chocobo, search your library for a land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                pump_all(birds().you_control(), Amount::Fixed(1)),
            )
            .with_text("Landfall — Whenever a land you control enters, Birds you control get +1/+0 until end of turn."),
        ),
    )
}
