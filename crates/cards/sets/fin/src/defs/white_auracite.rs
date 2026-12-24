use crate::helpers::*;
use crate::ids::WHITE_AURACITE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// White Auracite: When this artifact enters, exile target nonland permanent an opponent controls until this artifact leaves the battlefield.
// {T}: Add {W}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WHITE_AURACITE, "White Auracite", "{2}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                },
            )
            .with_text("When this artifact enters, exile target nonland permanent an opponent controls until this artifact leaves the battlefield."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::White))
}
