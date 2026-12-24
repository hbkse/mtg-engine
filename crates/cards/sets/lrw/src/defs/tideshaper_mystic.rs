use crate::helpers::*;
use crate::ids::TIDESHAPER_MYSTIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Tideshaper Mystic: {T}: Target land becomes the basic land type of your choice until end of turn. Activate only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDESHAPER_MYSTIC,
        "Tideshaper Mystic",
        "{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_ability(
        activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            // Rules 305.7 / 611.2c: the type is chosen as it resolves and
            // replaces the land's other land types.
            Effect::seq(vec![
                Effect::ChooseBasicLandType,
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_type: true,
                        ..Default::default()
                    }),
                ),
            ]),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{T}: Target land becomes the basic land type of your choice until end of turn. Activate only during your turn."),
    )
}
