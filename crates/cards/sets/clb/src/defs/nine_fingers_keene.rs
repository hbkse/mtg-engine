use crate::helpers::*;
use crate::ids::NINE_FINGERS_KEENE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Nine-Fingers Keene: Menace
// Ward—Pay 9 life.
// Whenever Nine-Fingers Keene deals combat damage to a player, look at the top nine cards of your library. You may put a Gate card from among them onto the battlefield. Then if you control nine or more Gates, put the rest into your hand. Otherwise, put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let rest =
        || Objects::Matching(ObjectFilter::card_in_library().among(Objects::named("looked at")));
    CardDefinition::creature(NINE_FINGERS_KEENE, "Nine-Fingers Keene", "{1}{B}{G}{U}", &["Human", "Rogue"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::ward("", 9))
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "looked at",
                        Objects::TopOfLibrary {
                            of: PlayerRef::Controller,
                            count: Box::new(Amount::Fixed(9)),
                        },
                    ),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(9),
                        filter: ObjectFilter::card_in_library().subtype("Gate"),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                    Effect::if_else(
                        control_at_least(
                            ObjectFilter::permanent().subtype("Gate").you_control(),
                            9,
                        ),
                        Effect::ReturnToHand(rest()),
                        Effect::PutIntoLibrary {
                            what: rest(),
                            position: LibraryPosition::BottomInRandomOrder,
                        },
                    ),
                ]),
            )
            .with_text("Whenever Nine-Fingers Keene deals combat damage to a player, look at the top nine cards of your library. You may put a Gate card from among them onto the battlefield. Then if you control nine or more Gates, put the rest into your hand. Otherwise, put the rest on the bottom of your library in a random order."),
        )
}
