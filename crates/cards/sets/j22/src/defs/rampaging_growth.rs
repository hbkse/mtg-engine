use crate::helpers::*;
use crate::ids::RAMPAGING_GROWTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Rampaging Growth: Search your library for a basic land card, put it onto the battlefield, then shuffle. Until end of turn, that land becomes a 4/3 Insect creature with reach and haste. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAMPAGING_GROWTH, "Rampaging Growth", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::Battlefield).named("found"),
            Effect::until_end_of_turn(
                Objects::named("found"),
                // Rule 205.1b: "it's still a land".
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: strings(&["Insect"]),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Reach),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    set_base_pt: Some((4, 3)),
                    ..Default::default()
                }),
            ),
        ]),
    )
}
