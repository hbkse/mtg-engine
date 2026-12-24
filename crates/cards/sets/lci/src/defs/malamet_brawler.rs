use crate::ids::MALAMET_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Malamet Brawler: Whenever this creature attacks, target attacking creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALAMET_BRAWLER,
        "Malamet Brawler",
        "{1}{G}",
        &["Cat", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        )
        .with_text("Whenever this creature attacks, target attacking creature gains trample until end of turn."),
    )
}
