use crate::helpers::*;
use crate::ids::MISTFORM_WALL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Mistform Wall: This creature has defender as long as it's a Wall.
// {1}: This creature becomes the creature type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTFORM_WALL,
        "Mistform Wall",
        "{2}{U}",
        &["Illusion", "Wall"],
        1,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached_self().subtype("Wall"),
        ability: Box::new(Ability::Keyword(Keyword::Defender)),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCreatureType,
                // Rule 205.1a: it replaces its creature types.
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_type: true,
                        ..Default::default()
                    }),
                ),
            ]),
        )
        .with_text(
            "{1}: This creature becomes the creature type of your choice until end of turn.",
        ),
    )
}
