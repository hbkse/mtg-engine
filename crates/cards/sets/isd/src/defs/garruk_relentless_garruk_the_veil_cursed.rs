use crate::helpers::*;
use crate::ids::GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Garruk Relentless: When Garruk has two or fewer loyalty counters on him, transform him.
// 0: Garruk deals 3 damage to target creature. That creature deals damage equal to its power to him.
// 0: Create a 2/2 green Wolf creature token.
// // Garruk, the Veil-Cursed: +1: Create a 1/1 black Wolf creature token with deathtouch.
// −1: Sacrifice a creature. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle.
// −3: Creatures you control gain trample and get +X/+X until end of turn, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED,
        "Garruk Relentless",
        "{3}{G}",
        "Garruk",
        3,
    )
    .legendary()
    // Rule 603.8: a state trigger.
    .with_ability(
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::Loyalty),
                },
                n: 3,
            }))),
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("When Garruk has two or fewer loyalty counters on him, transform him."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(3, 0),
                Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("0: Garruk deals 3 damage to target creature. That creature deals damage equal to its power to him."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("isd", token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("0: Create a 2/2 green Wolf creature token."),
    )
    .with_back_face({
        let mut back = CardDefinition::planeswalker(
            GARRUK_RELENTLESS_GARRUK_THE_VEIL_CURSED,
            "Garruk, the Veil-Cursed",
            "",
            "Garruk",
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Green])
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::create_tokens(token("isd", token_ids::WOLF_1_1_BLACK), 1),
            )
            .with_text("+1: Create a 1/1 black Wolf creature token with deathtouch."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::Controller,
                        filter: creatures_you_control(),
                        count: Amount::Fixed(1),
                    },
                    Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::Sacrificed),
                            window: Window::ThisResolution,
                        },
                        Effect::search_library(
                            ObjectFilter::card_in_library().with_type(CardType::Creature),
                            1,
                            CardDestination::Hand,
                        ),
                    ),
                ]),
            )
            .with_text("−1: Sacrifice a creature. If you do, search your library for a creature card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: count(creature_card_in_your_graveyard()),
                        toughness: count(creature_card_in_your_graveyard()),
                    },
                    Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
                ]),
            )
            .with_text("−3: Creatures you control gain trample and get +X/+X until end of turn, where X is the number of creature cards in your graveyard."),
        );
        // The back face has no printed loyalty: Garruk keeps the counters he had (712.8).
        back.loyalty = None;
        back
    })
}
