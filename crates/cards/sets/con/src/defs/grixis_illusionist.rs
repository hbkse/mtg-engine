use crate::ids::GRIXIS_ILLUSIONIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Grixis Illusionist: {T}: Target land you control becomes the basic land type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRIXIS_ILLUSIONIST, "Grixis Illusionist", "{U}", &["Human", "Wizard"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )],
                Effect::seq(vec![
                    Effect::ChooseBasicLandType,
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_type: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{T}: Target land you control becomes the basic land type of your choice until end of turn."),
        )
}
