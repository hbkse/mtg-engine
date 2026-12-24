use crate::helpers::*;
use crate::ids::CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Civilized Scholar: {T}: Draw a card, then discard a card. If a creature card is discarded this way, untap this creature, then transform it.
// // Homicidal Brute: At the beginning of your end step, if this creature didn't attack this turn, tap this creature, then transform it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE,
        "Civilized Scholar",
        "{2}{U}",
        &["Human", "Advisor"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                loot(),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::Discarded)
                            .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature)),
                        window: Window::ThisResolution,
                    },
                    Effect::seq(vec![
                        Effect::Untap(Objects::This),
                        Effect::Transform(Objects::This),
                    ]),
                ),
            ]),
        )
        .with_text("{T}: Draw a card, then discard a card. If a creature card is discarded this way, untap this creature, then transform it."),
    )
    .with_back_face(
        CardDefinition::creature(
            CIVILIZED_SCHOLAR_HOMICIDAL_BRUTE,
            "Homicidal Brute",
            "",
            &["Human", "Mutant"],
            5,
            1,
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().attacked_this_turn(),
                })),
                vec![],
                Effect::seq(vec![
                    Effect::Tap(Objects::This),
                    Effect::Transform(Objects::This),
                ]),
            )
            .with_text("At the beginning of your end step, if this creature didn't attack this turn, tap this creature, then transform it."),
        ),
    )
}
