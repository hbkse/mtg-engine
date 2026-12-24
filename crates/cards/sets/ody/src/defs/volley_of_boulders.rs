use crate::ids::VOLLEY_OF_BOULDERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Volley of Boulders: Volley of Boulders deals 6 damage divided as you choose among any number of targets.
// Flashback {R}{R}{R}{R}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLLEY_OF_BOULDERS, "Volley of Boulders", "{8}{R}")
        // Rule 601.2d: the division is announced with the targets.
        .spell(
            vec![TargetSpec::any_target().divided(6)],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
        .with_ability(Ability::flashback("{R}{R}{R}{R}{R}{R}"))
}
