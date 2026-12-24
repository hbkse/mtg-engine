use crate::ids::CINDER_PYROMANCER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cinder Pyromancer: {T}: This creature deals 1 damage to target player or planeswalker.
// Whenever you cast a red spell, you may untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CINDER_PYROMANCER,
        "Cinder Pyromancer",
        "{2}{R}",
        &["Elemental", "Shaman"],
        0,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{T}: This creature deals 1 damage to target player or planeswalker."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a red spell, you may untap this creature."),
    )
}
