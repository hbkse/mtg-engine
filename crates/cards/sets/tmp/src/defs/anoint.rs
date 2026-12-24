use crate::ids::ANOINT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Anoint: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Prevent the next 3 damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANOINT, "Anoint", "{W}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(3)),
        )
}
