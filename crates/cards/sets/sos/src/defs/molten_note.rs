use crate::helpers::*;
use crate::ids::MOLTEN_NOTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Molten Note: Molten Note deals damage to target creature equal to the amount of mana spent to cast this spell. Untap all creatures you control.
// Flashback {6}{R}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MOLTEN_NOTE, "Molten Note", "{X}{R}{W}")
        .with_ability(Ability::flashback("{6}{R}{W}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: mana_spent_on(Objects::This),
                },
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ]),
        )
}
