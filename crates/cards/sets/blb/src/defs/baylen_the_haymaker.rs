use crate::helpers::*;
use crate::ids::BAYLEN_THE_HAYMAKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Baylen, the Haymaker: Tap two untapped tokens you control: Add one mana of any color.
// Tap three untapped tokens you control: Draw a card.
// Tap four untapped tokens you control: Put three +1/+1 counters on Baylen. It gains trample until end of turn.
pub fn card() -> CardDefinition {
    let tap_tokens = |count| {
        Cost::tap_matching(
            ObjectFilter::permanent()
                .you_control()
                .token(true)
                .tapped(false),
            count,
        )
    };
    CardDefinition::creature(
        BAYLEN_THE_HAYMAKER,
        "Baylen, the Haymaker",
        "{R}{G}{W}",
        &["Rabbit", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_ability(mana_ability(
        vec![tap_tokens(2)],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
    .with_ability(
        Ability::activated(vec![tap_tokens(3)], vec![], Effect::draw(1))
            .with_text("Tap three untapped tokens you control: Draw a card."),
    )
    .with_ability(
        Ability::activated(
            vec![tap_tokens(4)],
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 3),
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("Tap four untapped tokens you control: Put three +1/+1 counters on Baylen. It gains trample until end of turn."),
    )
}
