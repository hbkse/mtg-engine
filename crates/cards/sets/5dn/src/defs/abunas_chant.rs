use crate::ids::ABUNAS_CHANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Abuna's Chant: Choose one —
// • You gain 5 life.
// • Prevent the next 5 damage that would be dealt to target creature this turn.
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABUNAS_CHANT, "Abuna's Chant", "{3}{W}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            (vec![], Effect::gain_life(5)),
            (
                vec![TargetSpec::creature()],
                Effect::prevent_next_damage_to_target(DamageTo::Target(0), Amount::Fixed(5)),
            ),
        ])
}
