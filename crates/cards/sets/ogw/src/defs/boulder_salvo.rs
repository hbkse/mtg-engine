use crate::ids::BOULDER_SALVO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Boulder Salvo: Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Boulder Salvo deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOULDER_SALVO, "Boulder Salvo", "{4}{R}")
        .with_ability(Ability::surge("{1}{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
        )
}
