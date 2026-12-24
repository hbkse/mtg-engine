use crate::ids::NARCOMOEBA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Narcomoeba: Flying. When this card is put into your graveyard from your library, you may put it onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NARCOMOEBA, "Narcomoeba", "{1}{U}", &["Illusion"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            // Rule 113.6k: it can't trigger on the battlefield, so it
            // works from the graveyard.
            Ability::triggered_from_graveyard(
                Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Library),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                },
            )
            .with_text("When this card is put into your graveyard from your library, you may put it onto the battlefield."),
        )
}
