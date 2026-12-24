use crate::helpers::*;
use crate::ids::GILDED_ASSAULT_CART;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gilded Assault Cart: Trample
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
// Sacrifice two Treasures: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let treasure =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure").you_control());
    CardDefinition::artifact(GILDED_ASSAULT_CART, "Gilded Assault Cart", "{1}{R}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::crew(2))
        .with_ability(
            from_graveyard(
                vec![treasure(), treasure()],
                vec![],
                Effect::ReturnToHand(Objects::This),
                false,
            )
            .with_text(
                "Sacrifice two Treasures: Return this card from your graveyard to your hand.",
            ),
        )
}
