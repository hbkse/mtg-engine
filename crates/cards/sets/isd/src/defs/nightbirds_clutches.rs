use crate::ids::NIGHTBIRDS_CLUTCHES;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::*;

// Nightbird's Clutches: Up to two target creatures can't block this turn.
// Flashback {3}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NIGHTBIRDS_CLUTCHES, "Nightbird's Clutches", "{1}{R}")
        .with_ability(Ability::flashback("{3}{R}"))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        )
}
