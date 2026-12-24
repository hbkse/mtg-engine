use crate::ids::DREAMS_GRIP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Dream's Grip: Choose one —
// • Tap target permanent.
// • Untap target permanent.
// Entwine {1} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DREAMS_GRIP, "Dream's Grip", "{U}")
        .with_ability(Ability::entwine("{1}"))
        .modal(vec![
            (
                vec![TargetSpec::permanent()],
                Effect::Tap(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::permanent()],
                Effect::Untap(Objects::Target(0)),
            ),
        ])
}
