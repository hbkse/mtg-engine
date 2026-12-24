use crate::helpers::*;
use crate::ids::VRASKA_BETRAYALS_STING;
use crate::tokens::sacrifice_for_mana;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Vraska, Betrayal's Sting: Compleated ({B/P} can be paid with {B} or 2 life. If life was paid, this planeswalker enters with two fewer loyalty counters.)
// 0: You draw a card and lose 1 life. Proliferate.
// −2: Target creature becomes a Treasure artifact with "{T}, Sacrifice this artifact: Add one mana of any color" and loses all other card types and abilities.
// −9: If target player has fewer than nine poison counters, they get a number of poison counters equal to the difference.
pub fn card() -> CardDefinition {
    let poison = Amount::poison_counters(PlayerRef::Target(0));
    CardDefinition::planeswalker(
        VRASKA_BETRAYALS_STING,
        "Vraska, Betrayal's Sting",
        "{4}{B}{B/P}",
        "Vraska",
        6,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                lose(1, PlayerRef::Controller),
                Effect::Proliferate,
            ]),
        )
        .with_text("0: You draw a card and lose 1 life. Proliferate."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_types: Some(vec![CardType::Artifact]),
                    set_subtypes: Some(vec!["Treasure".into()]),
                    lose_all_abilities: true,
                    add_abilities: vec![sacrifice_for_mana(1)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        )
        .with_text("−2: Target creature becomes a Treasure artifact with \"{T}, Sacrifice this artifact: Add one mana of any color\" and loses all other card types and abilities."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![TargetSpec::player()],
            Effect::when(
                Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: poison.clone(),
                    n: 9,
                })),
                Effect::poison_counters(
                    PlayerRef::Target(0),
                    Amount::Minus(Box::new(Amount::Fixed(9)), Box::new(poison)),
                ),
            ),
        )
        .with_text("−9: If target player has fewer than nine poison counters, they get a number of poison counters equal to the difference."),
    )
}
