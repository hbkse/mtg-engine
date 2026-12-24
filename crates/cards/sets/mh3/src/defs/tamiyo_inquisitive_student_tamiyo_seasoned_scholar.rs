use crate::helpers::*;
use crate::ids::TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tamiyo, Inquisitive Student: Flying
// Whenever Tamiyo attacks, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// When you draw your third card in a turn, exile Tamiyo, then return her to the battlefield transformed under her owner's control.
// // Tamiyo, Seasoned Scholar: +2: Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -1/-0 until end of turn.
// −3: Return target instant or sorcery card from your graveyard to your hand. If it's a green card, add one mana of any color.
// −7: Draw cards equal to half the number of cards in your library, rounded up. You get an emblem with "You have no maximum hand size."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR,
        "Tamiyo, Inquisitive Student",
        "{U}",
        &["Moonfolk", "Wizard"],
        0,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::investigate())
            .with_text("Whenever Tamiyo attacks, investigate."),
    )
    .with_ability(
        // Rule 712.11a: she returns transformed.
        Ability::triggered(
            Trigger::draws(Who::You, Some(3)),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
        .with_text("When you draw your third card in a turn, exile Tamiyo, then return her to the battlefield transformed under her owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            TAMIYO_INQUISITIVE_STUDENT_TAMIYO_SEASONED_SCHOLAR,
            "Tamiyo, Seasoned Scholar",
            "",
            "Tamiyo",
            2,
        )
        .legendary()
        .with_color_indicator(&[Color::Green, Color::Blue])
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                // Rule 603.7b: a delayed trigger lasting until your next
                // turn.
                Effect::delayed(
                    DelayedAt::WheneverUntilYourNextTurn(Box::new(Trigger::attacks(
                        ObjectFilter::creature().attacking_you_or_your_planeswalker(),
                    ))),
                    Effect::pump(Objects::Triggering, -1, 0),
                ),
            )
            .with_text("+2: Until your next turn, whenever a creature attacks you or a planeswalker you control, it gets -1/-0 until end of turn."),
        )
        .with_ability(
            Ability::loyalty(
                -3,
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)).named("returned"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("returned"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
                        },
                        Effect::produce(ManaProduce::Choice { options: all_colors(), count: 1 }),
                    ),
                ]),
            )
            .with_text("−3: Return target instant or sorcery card from your graveyard to your hand. If it's a green card, add one mana of any color."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        // Rule 107.1a: rounded up, as the card says.
                        count: Amount::Half {
                            of: Box::new(count(ObjectFilter::card_in_library().you_control())),
                            round_up: true,
                        },
                    },
                    Effect::CreateEmblem {
                        player: PlayerRef::Controller,
                        abilities: vec![Ability::Static(StaticAbility::NoMaximumHandSize)],
                    },
                ]),
            )
            .with_text("−7: Draw cards equal to half the number of cards in your library, rounded up. You get an emblem with \"You have no maximum hand size.\""),
        ),
    )
}
