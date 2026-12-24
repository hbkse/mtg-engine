use crate::ids::ICEFALL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Icefall: Destroy target artifact or land.
// Recover {R}{R} (When a creature is put into your graveyard from the battlefield, you may pay {R}{R}. If you do, return this card from your graveyard to your hand. Otherwise, exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ICEFALL, "Icefall", "{2}{R}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::recover("{R}{R}"))
}
