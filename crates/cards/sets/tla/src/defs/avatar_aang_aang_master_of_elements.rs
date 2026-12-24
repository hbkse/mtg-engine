use crate::helpers::{damage_each_opponent, plus_one};
use crate::ids::AVATAR_AANG_AANG_MASTER_OF_ELEMENTS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{Bending, EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Avatar Aang: Flying, firebending 2
// Whenever you waterbend, earthbend, firebend, or airbend, draw a card. Then if you've done all four this turn, transform Avatar Aang.
// // Aang, Master of Elements: Flying
// Spells you cast cost {W}{U}{B}{R}{G} less to cast. (This can reduce generic costs.)
// At the beginning of each upkeep, you may transform Aang, Master of Elements. If you do, you gain 4 life, draw four cards, put four +1/+1 counters on him, and he deals 4 damage to each opponent.
pub fn card() -> CardDefinition {
    let all_four = Condition::All(
        [Bending::Water, Bending::Earth, Bending::Fire, Bending::Air]
            .into_iter()
            .map(|b| Condition::happened_this_turn(EventFilter::bent(Who::You, b)))
            .collect(),
    );
    CardDefinition::creature(
        AVATAR_AANG_AANG_MASTER_OF_ELEMENTS,
        "Avatar Aang",
        "{R}{G}{W}{U}",
        &["Human", "Avatar", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::firebending(2))
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Bent).by(Who::You)),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::when(all_four, Effect::Transform(Objects::This)),
            ]),
        )
        .with_text("Whenever you waterbend, earthbend, firebend, or airbend, draw a card. Then if you've done all four this turn, transform Avatar Aang."),
    )
    .with_back_face(
        CardDefinition::creature(
            AVATAR_AANG_AANG_MASTER_OF_ELEMENTS,
            "Aang, Master of Elements",
            "",
            &["Avatar", "Ally"],
            6,
            6,
        )
        .legendary()
        .with_keywords(&[Keyword::Flying])
        // Rules 118.7b-d: each colored symbol reduces that mana, or generic
        // mana when the cost has none of it left.
        .with_ability(Ability::Static(StaticAbility::cost_reduction_mana(
            ObjectFilter::spell(),
            "{W}{U}{B}{R}{G}",
        )))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Transform(Objects::This),
                        Effect::gain_life(4),
                        Effect::draw(4),
                        plus_one(Objects::This, 4),
                        damage_each_opponent(4),
                    ])),
                },
            )
            .with_text("At the beginning of each upkeep, you may transform Aang, Master of Elements. If you do, you gain 4 life, draw four cards, put four +1/+1 counters on him, and he deals 4 damage to each opponent."),
        ),
    )
}
