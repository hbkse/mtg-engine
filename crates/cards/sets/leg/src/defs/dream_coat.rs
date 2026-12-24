use crate::helpers::*;
use crate::ids::DREAM_COAT;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Dream Coat: Enchant creature
// {0}: Enchanted creature becomes the color or colors of your choice. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DREAM_COAT, "Dream Coat", "{U}", ObjectFilter::creature()).with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(
                vec![mana("{0}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseColors,
                    Effect::Continuous {
                        what: Objects::Attached,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_chosen_color: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
        })
        .with_text("{0}: Enchanted creature becomes the color or colors of your choice. Activate only once each turn."),
    )
}
