use crate::ids::HYDRO_MAN_FLUID_FELON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Hydro-Man, Fluid Felon: Whenever you cast a blue spell, if Hydro-Man is a creature, he gets +1/+1 until end of turn.
// At the beginning of your end step, untap Hydro-Man. Until your next turn, he becomes a land and gains "{T}: Add {U}." (He's not a creature during that time.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HYDRO_MAN_FLUID_FELON,
        "Hydro-Man, Fluid Felon",
        "{U}{U}",
        &["Elemental", "Villain"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Blue)),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature(),
            },
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever you cast a blue spell, if Hydro-Man is a creature, he gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::This),
                // Rule 205.1a: "becomes a land" replaces his card types, so
                // his creature types go too.
                Effect::UntilYourNextTurn(Box::new(Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_types: Some(vec![Land]),
                        set_subtypes: Some(vec![]),
                        add_abilities: vec![Ability::tap_for_mana(ManaType::Blue)],
                        ..Default::default()
                    }),
                ))),
            ]),
        )
        .with_text("At the beginning of your end step, untap Hydro-Man. Until your next turn, he becomes a land and gains \"{T}: Add {U}.\""),
    )
}
