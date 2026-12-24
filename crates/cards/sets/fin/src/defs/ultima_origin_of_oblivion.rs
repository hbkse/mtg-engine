use crate::helpers::*;
use crate::ids::ULTIMA_ORIGIN_OF_OBLIVION;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, ForAsLongAs, ManaProduce, Objects,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ultima, Origin of Oblivion: Flying
// Whenever Ultima attacks, put a blight counter on target land. For as long as that land has a blight counter on it, it loses all land types and abilities and has "{T}: Add {C}."
// Whenever you tap a land for {C}, add an additional {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULTIMA_ORIGIN_OF_OBLIVION,
        "Ultima, Origin of Oblivion",
        "{5}",
        &["God"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: named("blight"),
                    count: Amount::Fixed(1),
                },
                // Rule 611.2b: for as long as the counter is there (layers 4
                // and 6: it loses its land types and abilities, then gains
                // the mana ability).
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().with_counter(named("blight")),
                    },
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_land_types: true,
                            lose_all_abilities: true,
                            add_abilities: vec![Ability::tap_for_mana(ManaType::Colorless)],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("Whenever Ultima attacks, put a blight counter on target land. For as long as that land has a blight counter on it, it loses all land types and abilities and has \"{T}: Add {C}.\""),
    )
    .with_ability(
        // Rules 106.12a / 605.1b: a triggered mana ability.
        Ability::triggered(
            Trigger::TappedForManaOfType {
                what: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                mana: ManaType::Colorless,
            },
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Colorless])),
        )
        .with_text("Whenever you tap a land for {C}, add an additional {C}."),
    )
}
