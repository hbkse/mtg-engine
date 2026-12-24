use crate::helpers::*;
use crate::ids::GNAW_TO_THE_BONE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gnaw to the Bone: You gain 2 life for each creature card in your graveyard.
// Flashback {2}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GNAW_TO_THE_BONE, "Gnaw to the Bone", "{2}{G}")
        .with_ability(Ability::flashback("{2}{G}"))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(count(creature_card_in_your_graveyard())), 2),
            },
        )
}
