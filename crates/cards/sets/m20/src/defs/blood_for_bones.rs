use crate::helpers::*;
use crate::ids::BLOOD_FOR_BONES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};

// Blood for Bones: As an additional cost to cast this spell, sacrifice a creature.
// Return a creature card from your graveyard to the battlefield, then return another creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    // The first card has left the graveyard by the time the second is
    // chosen, so the second is always another card.
    let return_one = |destination| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::Graveyard,
        filter: creature_card_in_your_graveyard(),
        min: 1,
        max: 1,
        destination,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::sorcery(BLOOD_FOR_BONES, "Blood for Bones", "{3}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                return_one(CardDestination::Battlefield),
                return_one(CardDestination::Hand),
            ]),
        )
}
