use crate::helpers::*;
use crate::ids::INFERNAL_REBIRTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Infernal Rebirth: Return one or two target creature cards from your graveyard to your hand.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    let target = || TargetSpec::object(creature_card_in_your_graveyard());
    CardDefinition::instant(INFERNAL_REBIRTH, "Infernal Rebirth", "{3}{B}")
        .spell(
            vec![target(), target().optional()],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
