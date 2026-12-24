use crate::ids::RETETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Retether: Return each Aura card from your graveyard to the battlefield. Only creatures can be enchanted this way. (Aura cards that can't enchant a creature on the battlefield remain in your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETETHER, "Retether", "{3}{W}").spell(
        vec![],
        Effect::PutOntoBattlefield {
            what: Objects::Matching(ObjectFilter::card_in_graveyard().subtype("Aura").you_own()),
            owner_controls: false,
            under: None,
            // Rule 303.4f: each Aura's controller chooses a creature for it.
            attached_to: Some(Objects::Matching(ObjectFilter::creature())),
            tapped: false,
            counters: vec![],
        },
    )
}
