use crate::ids::CREEPING_RENAISSANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Creeping Renaissance: Choose a permanent type. Return all cards of the chosen type from your graveyard to your hand.
// Flashback {5}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CREEPING_RENAISSANCE, "Creeping Renaissance", "{3}{G}{G}")
        .with_ability(Ability::flashback("{5}{G}{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rules 608.2d / 110.4.
                Effect::ChoosePermanentType,
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .chosen_card_type(),
                )),
            ]),
        )
}
