use crate::helpers::*;
use crate::ids::SURGING_DEMENTIA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Surging Dementia: Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. You may cast spells with the same name as this spell from among those cards without paying their mana costs. Put the rest on the bottom of your library.)
// Target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURGING_DEMENTIA, "Surging Dementia", "{1}{B}")
        .with_ability(Ability::ripple(4))
        .spell(
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
}
