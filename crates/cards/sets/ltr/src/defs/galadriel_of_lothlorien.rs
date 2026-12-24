use crate::ids::GALADRIEL_OF_LOTHLORIEN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Galadriel of Lothlórien: Whenever the Ring tempts you, if you chose a creature other than Galadriel as your Ring-bearer, scry 3.
// Whenever you scry, you may reveal the top card of your library. If a land card is revealed this way, put it onto the battlefield tapped.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        GALADRIEL_OF_LOTHLORIEN,
        "Galadriel of Lothlórien",
        "{1}{G}{U}",
        &["Elf", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_choose_ring_bearer(ObjectFilter::creature().other()),
            vec![],
            Effect::scry(3),
        )
        .with_text("Whenever the Ring tempts you, if you chose a creature other than Galadriel as your Ring-bearer, scry 3."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::scries(Who::You),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        },
                        Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            tapped: true,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever you scry, you may reveal the top card of your library. If a land card is revealed this way, put it onto the battlefield tapped."),
    )
}
