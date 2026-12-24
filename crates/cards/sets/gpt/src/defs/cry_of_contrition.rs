use crate::helpers::*;
use crate::ids::CRY_OF_CONTRITION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Cry of Contrition: Target player discards a card.
// Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)
// When the creature this card haunts dies, target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRY_OF_CONTRITION, "Cry of Contrition", "{B}")
        .spell(
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_ability(Ability::haunt_spell())
        .with_ability(
            Ability::when_haunted_dies(
                vec![TargetSpec::player()],
                discard_for(1, PlayerRef::Target(0)),
            )
            .with_text("When the creature this card haunts dies, target player discards a card."),
        )
}
