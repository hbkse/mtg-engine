use crate::helpers::*;
use crate::ids::EVIE_FRYE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Evie Frye: Partner with Jacob Frye (When this creature enters, target player may put Jacob into their hand from their library, then shuffle.)
// {1}, {T}: Draw a card, then discard a card. When you discard a creature card this way, target creature you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EVIE_FRYE, "Evie Frye", "{1}{U}", &["Human", "Assassin"], 2, 1)
        .legendary()
        .with_keywords(&[Keyword::Partner])
        .with_ability(
            // Rule 702.124j: "target player may search their library for a
            // card named [name], reveal it, put it into their hand, then
            // shuffle"; the rest matters only in Commander.
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::player()],
                Effect::ForEachPlayer {
                    players: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::search_library(
                                ObjectFilter::card_in_library().named("Jacob Frye"),
                                1,
                                CardDestination::Hand,
                            )
                            .named("found"),
                            Effect::Reveal(Objects::named("found")),
                        ])),
                    }),
                },
            )
            .with_text("Partner with Jacob Frye (When this creature enters, target player may put Jacob into their hand from their library, then shuffle.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    discard(1).named("discarded"),
                    // Rule 603.12: the reflexive trigger chooses its target
                    // as it's put on the stack.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("discarded"),
                            filter: ObjectFilter::in_zone(FilterZone::Any)
                                .with_type(CardType::Creature),
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(creatures_you_control())],
                            effect: Box::new(Effect::restrict(
                                Objects::Target(0),
                                Restriction::CantBeBlocked,
                            )),
                        },
                    ),
                ]),
            )
            .with_text("{1}, {T}: Draw a card, then discard a card. When you discard a creature card this way, target creature you control can't be blocked this turn."),
        )
}
