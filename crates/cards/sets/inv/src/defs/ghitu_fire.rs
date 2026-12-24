use crate::helpers::*;
use crate::ids::GHITU_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ghitu Fire: You may cast this spell as though it had flash if you pay {2} more to cast it. (You may cast it any time you could cast an instant.)
// Ghitu Fire deals X damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHITU_FIRE, "Ghitu Fire", "{X}{R}")
        .with_ability(Ability::FlashIfPaying(cost("{2}")))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
}
