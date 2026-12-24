use crate::helpers::*;
use crate::ids::TURTLE_DUCK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Turtle-Duck: {3}: Until end of turn, this creature has base power 4 and gains trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TURTLE_DUCK, "Turtle-Duck", "{G}", &["Turtle", "Bird"], 0, 4)
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![],
                // Rule 613.4b: base power only; toughness stays.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_base_power: Some(4),
                        add_abilities: vec![Ability::Keyword(Keyword::Trample)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{3}: Until end of turn, this creature has base power 4 and gains trample."),
        )
}
