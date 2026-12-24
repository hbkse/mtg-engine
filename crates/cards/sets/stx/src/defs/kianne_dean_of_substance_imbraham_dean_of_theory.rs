use crate::helpers::*;
use crate::ids::KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kianne, Dean of Substance: {T}: Exile the top card of your library. If it's a land card, put it into your hand. Otherwise, put a study counter on it.
// {4}{G}: Create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on it for each different mana value among nonland cards you own in exile with study counters on them.
// // Imbraham, Dean of Theory: Flying
// {X}{U}{U}, {T}: Exile the top X cards of your library and put a study counter on each of them. Then you may put a card you own in exile with a study counter on it into your hand.
pub fn card() -> CardDefinition {
    let top = |n: Amount| Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(n),
    };
    let studied = || {
        ObjectFilter::card_in_exile()
            .you_own()
            .with_counter(named("study"))
    };
    CardDefinition::creature(
        KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY,
        "Kianne, Dean of Substance",
        "{2}{G}",
        &["Elf", "Druid"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::exile(top(Amount::Fixed(1))).named("exiled"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land),
                    },
                    Effect::ReturnToHand(Objects::named("exiled")),
                    put_counters(Objects::named("exiled"), named("study"), 1),
                ),
            ]),
        )
        .with_text("{T}: Exile the top card of your library. If it's a land card, put it into your hand. Otherwise, put a study counter on it."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
                Effect::PutCounters {
                    on: Objects::named("created"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Aggregate {
                        over: Objects::Matching(studied().not_type(CardType::Land)),
                        what: Aggregate::DistinctManaValues,
                    },
                },
            ]),
        )
        .with_text("{4}{G}: Create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on it for each different mana value among nonland cards you own in exile with study counters on them."),
    )
    .with_modal_back_face(
        CardDefinition::creature(
            KIANNE_DEAN_OF_SUBSTANCE_IMBRAHAM_DEAN_OF_THEORY,
            "Imbraham, Dean of Theory",
            "{2}{U}{U}",
            &["Bird", "Wizard"],
            3,
            3,
        )
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{X}{U}{U}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::exile(top(Amount::X)).named("exiled"),
                    put_counters(Objects::named("exiled"), named("study"), 1),
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: studied(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("{X}{U}{U}, {T}: Exile the top X cards of your library and put a study counter on each of them. Then you may put a card you own in exile with a study counter on it into your hand."),
        ),
    )
}
