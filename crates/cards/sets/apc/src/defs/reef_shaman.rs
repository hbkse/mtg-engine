use crate::ids::REEF_SHAMAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reef Shaman: {T}: Target land becomes the basic land type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REEF_SHAMAN,
        "Reef Shaman",
        "{U}",
        &["Merfolk", "Shaman"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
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
        .with_text(
            "{T}: Target land becomes the basic land type of your choice until end of turn.",
        ),
    )
}
