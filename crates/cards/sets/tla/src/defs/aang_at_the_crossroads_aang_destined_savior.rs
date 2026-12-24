use crate::helpers::land_you_control;
use crate::ids::AANG_AT_THE_CROSSROADS_AANG_DESTINED_SAVIOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Aang, at the Crossroads: Flying
// When Aang enters, look at the top five cards of your library. You may put a creature card with mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
// When another creature you control leaves the battlefield, transform Aang at the beginning of the next upkeep.
// // Aang, Destined Savior: Flying
// Land creatures you control have vigilance.
// At the beginning of combat on your turn, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_AT_THE_CROSSROADS_AANG_DESTINED_SAVIOR,
        "Aang, at the Crossroads",
        "{2}{G}{W}{U}",
        &["Human", "Avatar", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .max_mana_value(4),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("When Aang enters, look at the top five cards of your library. You may put a creature card with mana value 4 or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        // Rule 701.27g: the delayed trigger transforms Aang only if he
        // hasn't transformed since it was created.
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::creature().you_control().other()),
            vec![],
            Effect::delayed(DelayedAt::NextUpkeep, Effect::Transform(Objects::This)),
        )
        .with_text("When another creature you control leaves the battlefield, transform Aang at the beginning of the next upkeep."),
    )
    .with_back_face(
        CardDefinition::creature(
            AANG_AT_THE_CROSSROADS_AANG_DESTINED_SAVIOR,
            "Aang, Destined Savior",
            "",
            &["Avatar", "Ally"],
            4,
            4,
        )
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::grant(
            // "Land creatures": both types.
            ObjectFilter::creature()
                .you_control()
                .any_of(vec![ObjectFilter::permanent().with_type(CardType::Land)]),
            Keyword::Vigilance,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![land_you_control()],
                Effect::earthbend(0, 2),
            )
            .with_text("At the beginning of combat on your turn, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)"),
        ),
    )
}
