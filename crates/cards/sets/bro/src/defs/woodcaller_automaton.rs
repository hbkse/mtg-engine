use crate::helpers::*;
use crate::ids::WOODCALLER_AUTOMATON;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, Quantity,
};
use mtg_engine_core::state::ContinuousEffectKind;

// Woodcaller Automaton: Prototype {2}{G}{G} — 3/3 (You may cast this spell with different mana cost, color, and size. It keeps its abilities and types.)
// When this creature enters, if you cast it, untap target land you control. It becomes a Treefolk creature with haste and base power and toughness equal to this creature's power and toughness. It's still a land.
pub fn card() -> CardDefinition {
    let of_this = |what| Amount::Quantity {
        of: Objects::This,
        what,
    };
    CardDefinition::creature(
        WOODCALLER_AUTOMATON,
        "Woodcaller Automaton",
        "{10}",
        &["Construct"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_prototype("{2}{G}{G}", 3, 3)
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                // Rule 611.2a: no duration, so it lasts while the land stays
                // on the battlefield; 205.1b: "still a land", the creature
                // type added.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Treefolk".to_string()],
                        add_abilities: vec![Ability::Keyword(Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
                // Rule 608.2h: this creature's power and toughness as the
                // ability resolves.
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    of_this(Quantity::Power),
                    of_this(Quantity::Toughness),
                    false,
                ),
            ]),
        )
        .with_text("When this creature enters, if you cast it, untap target land you control. It becomes a Treefolk creature with haste and base power and toughness equal to this creature's power and toughness. It's still a land."),
    )
}
