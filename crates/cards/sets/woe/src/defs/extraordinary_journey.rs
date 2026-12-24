use crate::ids::EXTRAORDINARY_JOURNEY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Extraordinary Journey: When this enchantment enters, exile up to X target creatures. For each of those cards, its owner may play it for as long as it remains exiled.
// Whenever one or more nontoken creatures enter, if one or more of them entered from exile or was cast from exile, you draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let may_play = |owner: ControllerFilter, player: Option<PlayerRef>| Effect::MayPlay {
        what: Objects::Matching(
            ObjectFilter::card_in_exile()
                .among(Objects::named("exiled"))
                .owned_by(owner),
        ),
        choose: None,
        until: PlayUntil::WhileExiled,
        free: false,
        cast_only: false,
        terms: PlayTerms {
            player,
            ..Default::default()
        },
    };
    let nontoken_creatures = || ObjectFilter::creature().token(false);
    CardDefinition::enchantment(EXTRAORDINARY_JOURNEY, "Extraordinary Journey", "{X}{X}{U}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().up_to_x()],
                Effect::seq(vec![
                    Effect::exile(Objects::EachTarget).named("exiled"),
                    // "Its owner may play it": each owner for their own cards.
                    may_play(ControllerFilter::You, None),
                    may_play(ControllerFilter::Opponent, Some(PlayerRef::EachOpponent)),
                ]),
            )
            .with_text("When this enchantment enters, exile up to X target creatures. For each of those cards, its owner may play it for as long as it remains exiled."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::OneOrMore(
                        EventFilter::enters(nontoken_creatures())
                            .with(EventPredicate::From(FilterZone::Exile)),
                    ),
                    Trigger::OneOrMore(EventFilter::enters(
                        nontoken_creatures().cast_from(FilterZone::Exile),
                    )),
                ]),
                vec![],
                Effect::draw(1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more nontoken creatures enter, if one or more of them entered from exile or was cast from exile, you draw a card. This ability triggers only once each turn."),
        )
}
