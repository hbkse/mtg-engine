use crate::helpers::*;
use crate::ids::VENGEFUL_ARCHON;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vengeful Archon: Flying
// {X}: Prevent the next X damage that would be dealt to you this turn. If damage is prevented this way, this creature deals that much damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENGEFUL_ARCHON,
        "Vengeful Archon",
        "{4}{W}{W}{W}",
        &["Archon"],
        7,
        7,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{X}")],
            vec![TargetSpec::player_or_planeswalker()],
            // Rule 615.5: the follow-up happens as damage is prevented.
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next(Amount::X)
                .then(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                })
                .effect(),
        )
        .with_text("{X}: Prevent the next X damage that would be dealt to you this turn. If damage is prevented this way, this creature deals that much damage to target player or planeswalker."),
    )
}
