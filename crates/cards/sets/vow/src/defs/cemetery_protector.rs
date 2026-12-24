use crate::helpers::*;
use crate::ids::CEMETERY_PROTECTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Cemetery Protector: Flash
// When this creature enters, exile a card from a graveyard.
// Whenever you play a land or cast a spell, if it shares a card type with the exiled card, create a 1/1 white Human creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEMETERY_PROTECTOR, "Cemetery Protector", "{2}{W}{W}", &["Human", "Soldier"], 3, 4)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }.named("chosen"),
                Effect::ExileWithSource(Objects::named("chosen")),
            ]))
            .with_text("When this creature enters, exile a card from a graveyard."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::AnyOf(vec![
                    Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                    Trigger::casts(Who::You, ObjectFilter::spell()),
                ]),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                        SharedQuality::CardType,
                        ObjectFilter::card_in_exile().exiled_with_source(),
                    ),
                },
                vec![],
                Effect::create_tokens(token("vow", token_ids::HUMAN_1_1_WHITE), 1),
            )
            .with_text("Whenever you play a land or cast a spell, if it shares a card type with the exiled card, create a 1/1 white Human creature token."),
        )
}
