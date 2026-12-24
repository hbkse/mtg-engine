use crate::helpers::*;
use crate::ids::UNNATURAL_SELECTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Unnatural Selection: {1}: Choose a creature type other than Wall. Target creature becomes that type until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNNATURAL_SELECTION, "Unnatural Selection", "{1}{U}").with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::choose_creature_type_other_than(&["Wall"]),
                Effect::until_end_of_turn(
                    Objects::Target(0),
                    // Rule 205.1a: the chosen type replaces its creature
                    // types.
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_type: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text("{1}: Choose a creature type other than Wall. Target creature becomes that type until end of turn."),
    )
}
