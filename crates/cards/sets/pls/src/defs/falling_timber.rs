use crate::ids::FALLING_TIMBER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, DamageShield, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Falling Timber: Kicker—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell.)
// Prevent all combat damage target creature would deal this turn. If this spell was kicked, prevent all combat damage another target creature would deal this turn.
pub fn card() -> CardDefinition {
    let prevent = |i| DamageShield::dealt_by(Objects::Target(i)).combat().effect();
    CardDefinition::instant(FALLING_TIMBER, "Falling Timber", "{2}{G}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )]))
        .spell(
            // "Another target": distinct from the first (rule 115.3).
            vec![TargetSpec::creature(), TargetSpec::creature().if_kicked()],
            Effect::seq(vec![
                prevent(0),
                Effect::if_else(Condition::Kicked, prevent(1), Effect::seq(vec![])),
            ]),
        )
}
