use crate::helpers::*;
use crate::ids::ASCENDANT_SPIRIT;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Ascendant Spirit: {S}{S}: This creature becomes a Spirit Warrior with base power and toughness 2/3.
// {S}{S}{S}: If this creature is a Warrior, put a flying counter on it and it becomes a Spirit Warrior Angel with base power and toughness 4/4.
// {S}{S}{S}{S}: If this creature is an Angel, put two +1/+1 counters on it and it gains "Whenever this creature deals combat damage to a player, draw a card."
pub fn card() -> CardDefinition {
    // Rules 613.1d / 613.4b / 611.2a: with no duration, for as long as it's
    // on the battlefield.
    let becomes = |subtypes: &[&str], pt: (i32, i32)| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            set_subtypes: Some(strings(subtypes)),
            set_base_pt: Some(pt),
            ..Default::default()
        }),
        until_end_of_turn: false,
    };
    let if_it_is = |subtype: &str, effect: Effect| {
        Effect::when(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().subtype(subtype),
            },
            effect,
        )
    };
    let draws = Ability::triggered(
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(Who::Any),
        ),
        vec![],
        Effect::draw(1),
    )
    .with_text("Whenever this creature deals combat damage to a player, draw a card.");
    CardDefinition::creature(ASCENDANT_SPIRIT, "Ascendant Spirit", "{U}", &["Spirit"], 1, 1)
        .with_supertype(Supertype::Snow)
        .with_ability(
            Ability::activated(vec![mana("{S}{S}")], vec![], becomes(&["Spirit", "Warrior"], (2, 3)))
                .with_text("{S}{S}: This creature becomes a Spirit Warrior with base power and toughness 2/3."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{S}{S}{S}")],
                vec![],
                if_it_is(
                    "Warrior",
                    Effect::seq(vec![
                        put_counters(Objects::This, named("flying"), 1),
                        becomes(&["Spirit", "Warrior", "Angel"], (4, 4)),
                    ]),
                ),
            )
            .with_text("{S}{S}{S}: If this creature is a Warrior, put a flying counter on it and it becomes a Spirit Warrior Angel with base power and toughness 4/4."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{S}{S}{S}{S}")],
                vec![],
                if_it_is(
                    "Angel",
                    Effect::seq(vec![
                        put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                        Effect::Continuous {
                            what: Objects::This,
                            kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                add_abilities: vec![draws],
                                ..Default::default()
                            }),
                            until_end_of_turn: false,
                        },
                    ]),
                ),
            )
            .with_text("{S}{S}{S}{S}: If this creature is an Angel, put two +1/+1 counters on it and it gains \"Whenever this creature deals combat damage to a player, draw a card.\""),
        )
}
