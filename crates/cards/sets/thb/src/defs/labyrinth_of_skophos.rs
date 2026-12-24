use crate::helpers::*;
use crate::ids::LABYRINTH_OF_SKOPHOS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Labyrinth of Skophos: {T}: Add {C}.
// {4}, {T}: Remove target attacking or blocking creature from combat.
pub fn card() -> CardDefinition {
    CardDefinition::land(LABYRINTH_OF_SKOPHOS, "Labyrinth of Skophos")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
                Effect::RemoveFromCombat(Objects::Target(0)),
            )
            .with_text("{4}, {T}: Remove target attacking or blocking creature from combat."),
        )
}
