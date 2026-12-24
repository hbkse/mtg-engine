use crate::helpers::*;
use crate::ids::INGENIOUS_SMITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Ingenious Smith: When this creature enters, look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// Whenever one or more artifacts you control enter, put a +1/+1 counter on this creature. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INGENIOUS_SMITH, "Ingenious Smith", "{1}{W}", &["Human", "Artificer"], 1, 1)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(4),
            filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
            min: 0,
            max: 1,
            destination: CardDestination::Hand,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
    .with_text("When this creature enters, look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."))
    .with_ability(Ability::triggered(
        Trigger::OneOrMore(EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact).you_control())),
        vec![],
        plus_one_counter(Objects::This),
    )
    .with_text("Whenever one or more artifacts you control enter, put a +1/+1 counter on this creature. This ability triggers only once each turn.")
    .triggers_only_once_each_turn())
}
