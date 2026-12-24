use crate::ids::UGIN_EYE_OF_THE_STORMS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, ManaProduce, Objects, PlayUntil};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Ugin, Eye of the Storms: When you cast this spell, exile up to one target permanent that's one or more colors.
// Whenever you cast a colorless spell, exile up to one target permanent that's one or more colors.
// +2: You gain 3 life and draw a card.
// 0: Add {C}{C}{C}.
// −11: Search your library for any number of colorless nonland cards, exile them, then shuffle. Until end of turn, you may cast those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    let one_or_more_colors =
        || ObjectFilter::permanent().with(Predicate::Color(Color::ALL.to_vec()));
    let colorless = |f: ObjectFilter| {
        f.with(Predicate::Not(Box::new(Predicate::Color(
            Color::ALL.to_vec(),
        ))))
    };
    CardDefinition::planeswalker(
        UGIN_EYE_OF_THE_STORMS,
        "Ugin, Eye of the Storms",
        "{7}",
        "Ugin",
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(one_or_more_colors()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When you cast this spell, exile up to one target permanent that's one or more colors."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, colorless(ObjectFilter::spell())),
            vec![TargetSpec::object(one_or_more_colors()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Whenever you cast a colorless spell, exile up to one target permanent that's one or more colors."),
    )
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::seq(vec![Effect::gain_life(3), Effect::draw(1)]),
        )
        .with_text("+2: You gain 3 life and draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        )
        .with_text("0: Add {C}{C}{C}."),
    )
    .with_ability(
        Ability::loyalty(
            -11,
            vec![],
            Effect::seq(vec![
                Effect::Search {
                    shuffle: true,
                    filter: colorless(ObjectFilter::card_in_library())
                        .not_type(CardType::Land),
                    max: Amount::Fixed(i32::MAX),
                    together: vec![],
                    destination: CardDestination::Exile,
                }.named("found"),
                Effect::MayPlay {
                    what: Objects::named("found"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("−11: Search your library for any number of colorless nonland cards, exile them, then shuffle. Until end of turn, you may cast those cards without paying their mana costs."),
    )
}
