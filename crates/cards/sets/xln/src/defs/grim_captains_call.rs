use crate::ids::GRIM_CAPTAINS_CALL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grim Captain's Call: Return a Pirate card from your graveyard to your hand, then do the same for Vampire, Dinosaur, and Merfolk.
pub fn card() -> CardDefinition {
    let one = |subtype: &str| {
        [
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .subtype(subtype),
                1,
            )
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]
    };
    let mut steps = vec![];
    for subtype in ["Pirate", "Vampire", "Dinosaur", "Merfolk"] {
        steps.extend(one(subtype));
    }
    CardDefinition::sorcery(GRIM_CAPTAINS_CALL, "Grim Captain's Call", "{2}{B}")
        .spell(vec![], Effect::seq(steps))
}
