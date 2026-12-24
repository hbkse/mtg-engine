use crate::ids::BARBED_LIGHTNING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Barbed Lightning: Choose one —
// • Barbed Lightning deals 3 damage to target creature.
// • Barbed Lightning deals 3 damage to target player or planeswalker.
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BARBED_LIGHTNING, "Barbed Lightning", "{2}{R}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            (
                vec![TargetSpec::creature()],
                Effect::damage(3, DamageTo::Target(0)),
            ),
            (
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(3, DamageTo::Target(0)),
            ),
        ])
}
