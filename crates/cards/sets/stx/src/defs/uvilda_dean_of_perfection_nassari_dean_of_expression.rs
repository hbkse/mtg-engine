use crate::helpers::*;
use crate::ids::UVILDA_DEAN_OF_PERFECTION_NASSARI_DEAN_OF_EXPRESSION;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Uvilda, Dean of Perfection: {T}: You may exile an instant or sorcery card from your hand and put three refine counters on it. It gains "At the beginning of your upkeep, if this card is exiled, remove a refine counter from it" and "When the last refine counter is removed from this card, if it's exiled, you may cast it. It costs {4} less to cast this way."
// // Nassari, Dean of Expression: At the beginning of your upkeep, exile the top card of each opponent's library. Until end of turn, you may cast spells from among those exiled cards, and you may spend mana as though it were mana of any color to cast those spells.
// Whenever you cast a spell from exile, put a +1/+1 counter on Nassari.
pub fn card() -> CardDefinition {
    let refine = || named("refine");
    let if_exiled = || {
        Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_exile(),
        })
    };
    // Rules 113.6b / 611.2c: for as long as the card stays in exile.
    let it_gains = |ability: Ability| Effect::Continuous {
        what: Objects::named("exiled"),
        kind: ContinuousEffectKind::GainAbility(Box::new(ability)),
        until_end_of_turn: false,
    };
    CardDefinition::creature(
        UVILDA_DEAN_OF_PERFECTION_NASSARI_DEAN_OF_EXPRESSION,
        "Uvilda, Dean of Perfection",
        "{2}{U}",
        &["Djinn", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Instant)
                        .with_type(CardType::Sorcery),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")).named("exiled"),
                put_counters(Objects::named("exiled"), refine(), 3),
                it_gains(
                    Ability::triggered_in_exile(
                        Trigger::your_upkeep(),
                        if_exiled(),
                        vec![],
                        Effect::RemoveCounters {
                            from: Objects::This,
                            counter: refine(),
                            count: Amount::Fixed(1),
                        },
                    )
                    .with_text("At the beginning of your upkeep, if this card is exiled, remove a refine counter from it."),
                ),
                it_gains(
                    Ability::triggered_in_exile(
                        Trigger::counters_removed(
                            ObjectFilter::card_in_exile().this(),
                            refine(),
                            true,
                        ),
                        if_exiled(),
                        vec![],
                        // Rules 608.2g / 601.2f.
                        Effect::may_cast(Objects::This, false).costing_less(4),
                    )
                    .with_text("When the last refine counter is removed from this card, if it's exiled, you may cast it. It costs {4} less to cast this way."),
                ),
            ]),
        )
        .with_text("{T}: You may exile an instant or sorcery card from your hand and put three refine counters on it. It gains \"At the beginning of your upkeep, if this card is exiled, remove a refine counter from it\" and \"When the last refine counter is removed from this card, if it's exiled, you may cast it. It costs {4} less to cast this way.\""),
    )
    .with_modal_back_face(
        CardDefinition::creature(
            UVILDA_DEAN_OF_PERFECTION_NASSARI_DEAN_OF_EXPRESSION,
            "Nassari, Dean of Expression",
            "{3}{R}{R}",
            &["Efreet", "Shaman"],
            4,
            4,
        )
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::EachOpponent,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            any_color: true,
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, exile the top card of each opponent's library. Until end of turn, you may cast spells from among those exiled cards, and you may spend mana as though it were mana of any color to cast those spells."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().cast_from(FilterZone::Exile)),
                vec![],
                plus_counter(Objects::This),
            )
            .with_text("Whenever you cast a spell from exile, put a +1/+1 counter on Nassari."),
        ),
    )
}
