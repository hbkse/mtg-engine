use crate::helpers::*;
use crate::ids::SANDSTORM_VERGE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::TargetSpec;

// Sandstorm Verge: {T}: Add {C}.
// {3}, {T}: Target creature can't block this turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(SANDSTORM_VERGE, "Sandstorm Verge")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text(
                "{3}, {T}: Target creature can't block this turn. Activate only as a sorcery.",
            ),
        )
}
