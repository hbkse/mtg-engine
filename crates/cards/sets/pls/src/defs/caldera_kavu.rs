use crate::helpers::*;
use crate::ids::CALDERA_KAVU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Caldera Kavu: {1}{B}: This creature gets +1/+1 until end of turn.
// {G}: This creature becomes the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CALDERA_KAVU, "Caldera Kavu", "{2}{R}", &["Kavu"], 2, 2)
        .with_ability(
            Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
                .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{G}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // Rules 608.2d / 611.2c.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("{G}: This creature becomes the color of your choice until end of turn."),
        )
}
