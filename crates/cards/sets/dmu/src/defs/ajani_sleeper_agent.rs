use crate::ids::AJANI_SLEEPER_AGENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ajani, Sleeper Agent: Compleated ({G/W/P} can be paid with {G}, {W}, or 2 life. If life was paid, this planeswalker enters with two fewer loyalty counters.)
// +1: Reveal the top card of your library. If it's a creature or planeswalker card, put it into your hand. Otherwise, you may put it on the bottom of your library.
// −3: Distribute three +1/+1 counters among up to three target creatures. They gain vigilance until end of turn.
// −6: You get an emblem with "Whenever you cast a creature or planeswalker spell, target opponent gets two poison counters."
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::planeswalker(
        AJANI_SLEEPER_AGENT,
        "Ajani, Sleeper Agent",
        "{1}{G}{G/W/P}{W}",
        "Ajani",
        4,
    )
    .legendary()
    .with_ability(Ability::compleated())
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library()
                            .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    },
                    Effect::ReturnToHand(top()),
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoLibrary {
                            what: top(),
                            position: LibraryPosition::Bottom,
                        }),
                    },
                ),
            ]),
        )
        .with_text("+1: Reveal the top card of your library. If it's a creature or planeswalker card, put it into your hand. Otherwise, you may put it on the bottom of your library."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            // Rules 115.6 / 601.2d: none, or each target gets at least one.
            vec![TargetSpec::creature().divided_among_up_to(3, 3)],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::EachTarget,
                    counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                    count: Amount::Listings,
                },
                Effect::gain_keyword(Objects::EachTarget, Keyword::Vigilance),
            ]),
        )
        .with_text("−3: Distribute three +1/+1 counters among up to three target creatures. They gain vigilance until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::you_cast(
                        ObjectFilter::spell().any_type(&[CardType::Creature, CardType::Planeswalker]),
                    ),
                    vec![TargetSpec::opponent()],
                    Effect::poison_counters(PlayerRef::Target(0), 2),
                )
                .with_text("Whenever you cast a creature or planeswalker spell, target opponent gets two poison counters.")],
            },
        )
        .with_text("−6: You get an emblem with \"Whenever you cast a creature or planeswalker spell, target opponent gets two poison counters.\""),
    )
}
