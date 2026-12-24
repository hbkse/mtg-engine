use crate::helpers::*;
use crate::ids::ARMORED_SKYHUNTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Armored Skyhunter: Flying
// Whenever this creature attacks, look at the top six cards of your library. You may put an Aura or Equipment card from among them onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control. Put the rest of those cards on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_SKYHUNTER,
        "Armored Skyhunter",
        "{3}{W}",
        &["Cat", "Knight"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(6),
                    // Rule 303.4g: an Aura with nothing to enchant can't be
                    // chosen.
                    filter: ObjectFilter::card_in_library()
                        .subtype("Aura")
                        .subtype("Equipment")
                        .could_enter_battlefield(ControllerFilter::You),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                }
                .named("put"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("put"),
                        filter: ObjectFilter::permanent().subtype("Equipment"),
                    },
                    Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: creatures_you_control()
                                .attachable_by_all(Objects::named("put")),
                            count: Amount::Fixed(1),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: true,
                            together: vec![],
                        }
                        .named("host"),
                        Effect::Attach {
                            what: Objects::named("put"),
                            to: Objects::named("host"),
                        },
                    ]),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, look at the top six cards of your library. You may put an Aura or Equipment card from among them onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control. Put the rest of those cards on the bottom of your library in a random order."),
    )
}
