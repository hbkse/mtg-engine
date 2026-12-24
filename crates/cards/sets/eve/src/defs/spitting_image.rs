use crate::helpers::*;
use crate::ids::SPITTING_IMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Spitting Image: Create a token that's a copy of target creature.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPITTING_IMAGE, "Spitting Image", "{4}{G/U}{G/U}")
        .with_ability(Ability::retrace())
        .spell(
            vec![TargetSpec::creature()],
            token_copy(Objects::Target(0), Default::default()),
        )
}
