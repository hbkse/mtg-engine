use crate::helpers::*;
use crate::ids::MISTFORM_SLIVER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Mistform Sliver: All Slivers have "{1}: This permanent becomes the creature type of your choice in addition to its other types until end of turn."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_SLIVER,
        "Mistform Sliver",
        "{1}{U}",
        &["Illusion", "Sliver"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Sliver"),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCreatureType,
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_chosen_type: true,
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("{1}: This permanent becomes the creature type of your choice in addition to its other types until end of turn."),
        ),
    }))
}
