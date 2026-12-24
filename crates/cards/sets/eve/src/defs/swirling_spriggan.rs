use crate::helpers::*;
use crate::ids::SWIRLING_SPRIGGAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Swirling Spriggan: {G/U}{G/U}: Target creature you control becomes the color or colors of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SWIRLING_SPRIGGAN, "Swirling Spriggan", "{2}{G}{G}", &["Goblin", "Shaman"], 3, 3)
        .with_ability(
            Ability::activated(
                vec![mana("{G/U}{G/U}")],
                vec![TargetSpec::object(creatures_you_control())],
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
            .with_text("{G/U}{G/U}: Target creature you control becomes the color or colors of your choice until end of turn."),
        )
}
