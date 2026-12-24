use crate::ids::KROVIKAN_ROT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Krovikan Rot: Destroy target creature with power 2 or less.
// Recover {1}{B}{B} (When a creature is put into your graveyard from the battlefield, you may pay {1}{B}{B}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(KROVIKAN_ROT, "Krovikan Rot", "{2}{B}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::recover("{1}{B}{B}"))
}
