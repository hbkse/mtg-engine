use crate::helpers::*;
use crate::ids::RAVENS_CRIME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Raven's Crime: Target player discards a card.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAVENS_CRIME, "Raven's Crime", "{B}")
        .with_ability(Ability::retrace())
        .spell(
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
}
