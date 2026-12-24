use crate::helpers::*;
use crate::ids::HOWLPACK_PIPER_WILDSONG_HOWLER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Howlpack Piper: This spell can't be countered.
// {1}{G}, {T}: You may put a creature card from your hand onto the battlefield. If it's a Wolf or Werewolf, untap this creature. Activate only as a sorcery.
// Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
// // Wildsong Howler: Whenever this creature enters or transforms into Wildsong Howler, look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Nightbound (If a player casts at least two spells during their own turn, it becomes day next turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOWLPACK_PIPER_WILDSONG_HOWLER,
        "Howlpack Piper",
        "{3}{G}",
        &["Human", "Werewolf"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("taken"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("taken"),
                        filter: ObjectFilter::creature().subtype("Wolf").subtype("Werewolf"),
                    },
                    Effect::Untap(Objects::This),
                ),
            ]),
        )
        .with_text("{1}{G}, {T}: You may put a creature card from your hand onto the battlefield. If it's a Wolf or Werewolf, untap this creature. Activate only as a sorcery."),
    )
    .with_ability(Ability::daybound())
    .with_back_face(
        CardDefinition::creature(
            HOWLPACK_PIPER_WILDSONG_HOWLER,
            "Wildsong Howler",
            "",
            &["Werewolf"],
            4,
            4,
        )
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::transforms_into_this(),
                ]),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever this creature enters or transforms into Wildsong Howler, look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
        .with_ability(Ability::nightbound()),
    )
}
