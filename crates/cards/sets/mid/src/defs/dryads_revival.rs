use crate::ids::DRYADS_REVIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dryad's Revival: Return target card from your graveyard to your hand.
// Flashback {4}{G} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRYADS_REVIVAL, "Dryad's Revival", "{2}{G}")
        .with_ability(Ability::flashback("{4}{G}"))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
