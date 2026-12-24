use crate::helpers::*;
use crate::ids::HEXHAVEN_DUELING_ARENA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hexhaven Dueling Arena: {T}: Add {C}. {2}, {T}: Target creature that attacked this turn becomes prepared. Activate only as a sorcery. (Only creatures with prepare spells can become prepared.) {4}, {T}: Target creature becomes prepared.
pub fn card() -> CardDefinition {
    CardDefinition::land(HEXHAVEN_DUELING_ARENA, "Hexhaven Dueling Arena")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![Cost::Mana(cost("{2}")), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().attacked_this_turn())],
                Effect::BecomePrepared(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Target creature that attacked this turn becomes prepared. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(cost("{4}")), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::BecomePrepared(Objects::Target(0)),
            )
            .with_text("{4}, {T}: Target creature becomes prepared."),
        )
}
