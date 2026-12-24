use crate::helpers::*;
use crate::ids::STARSCREAM_POWER_HUNGRY_STARSCREAM_SEEKER_LEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Starscream, Power Hungry: More Than Meets the Eye {2}{B} (You may cast this card converted for {2}{B}.)
// Flying
// Whenever you draw a card, if you're the monarch, target opponent loses 2 life.
// Whenever one or more creatures deal combat damage to you, convert Starscream.
// Starscream, Seeker Leader: Living metal (During your turn, this Vehicle is also a creature.)
// Flying, menace, haste
// Whenever Starscream deals combat damage to a player, if there is no monarch, that player becomes the monarch.
// Whenever you become the monarch, convert Starscream.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARSCREAM_POWER_HUNGRY_STARSCREAM_SEEKER_LEADER,
        "Starscream, Power Hungry",
        "{3}{B}",
        &["Robot"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{2}{B}"))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::draws(Who::You, None),
            Condition::you_are_the_monarch(),
            vec![TargetSpec::opponent()],
            lose(2, PlayerRef::Target(0)),
        )
        .with_text("Whenever you draw a card, if you're the monarch, target opponent loses 2 life."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::You, Some(true))
                    .source(ObjectFilter::creature()),
            ),
            vec![],
            Effect::Convert(Objects::This),
        )
        .with_text("Whenever one or more creatures deal combat damage to you, convert Starscream."),
    )
    .with_back_face(
        CardDefinition::artifact(
            STARSCREAM_POWER_HUNGRY_STARSCREAM_SEEKER_LEADER,
            "Starscream, Seeker Leader",
            "",
        )
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(2, 3)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::living_metal())
        .with_keywords(&[Keyword::Flying, Keyword::Menace, Keyword::Haste])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_deals_combat_damage_to_player(),
                Condition::no_monarch(),
                vec![],
                Effect::become_monarch(PlayerRef::Triggering),
            )
            .with_text("Whenever Starscream deals combat damage to a player, if there is no monarch, that player becomes the monarch."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::becomes_monarch(Who::You),
                vec![],
                Effect::Convert(Objects::This),
            )
            .with_text("Whenever you become the monarch, convert Starscream."),
        ),
    )
}
