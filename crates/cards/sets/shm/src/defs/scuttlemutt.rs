use crate::helpers::*;
use crate::ids::SCUTTLEMUTT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Scuttlemutt: {T}: Add one mana of any color.
// {T}: Target creature becomes the color or colors of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCUTTLEMUTT, "Scuttlemutt", "{3}", &["Scarecrow"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::ChooseColors,
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text(
                "{T}: Target creature becomes the color or colors of your choice until end of turn.",
            ),
        )
}
