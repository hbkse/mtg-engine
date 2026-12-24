use crate::helpers::*;
use crate::ids::GOBLIN_RESEARCHER;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Goblin Researcher: When this creature enters, exile the top card of your library. During any turn you attacked with this creature, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_RESEARCHER, "Goblin Researcher", "{3}{R}", &["Goblin", "Wizard"], 3, 3)
        .with_ability(Ability::when_enters(Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(1)),
            }).named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    // Rule 601.3: only during a turn you attacked with this
                    // creature, wherever it is by then.
                    condition: Some(Condition::Happened {
                        event: EventFilter::attacked(Who::You).object(ObjectFilter::attached_self()),
                        window: Window::ThisTurn,
                    }),
                    ..Default::default()
                },
            },
        ])).with_text("When this creature enters, exile the top card of your library. During any turn you attacked with this creature, you may play that card."))
}
