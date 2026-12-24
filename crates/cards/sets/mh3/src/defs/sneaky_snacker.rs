use crate::ids::SNEAKY_SNACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Sneaky Snacker: Flying
// When you draw your third card in a turn, return this card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNEAKY_SNACKER, "Sneaky Snacker", "{U}{B}", &["Faerie", "Rogue"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        // Rule 113.6: it works from the graveyard.
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::draws(Who::You, Some(3)),
                None,
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            )
            .with_text("When you draw your third card in a turn, return this card from your graveyard to the battlefield tapped."),
        )
}
