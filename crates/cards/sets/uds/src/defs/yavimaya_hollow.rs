use crate::helpers::*;
use crate::ids::YAVIMAYA_HOLLOW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Yavimaya Hollow: {T}: Add {C}.
// {G}, {T}: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::land(YAVIMAYA_HOLLOW, "Yavimaya Hollow")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{G}, {T}: Regenerate target creature."),
        )
}
