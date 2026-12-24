use crate::ids::NORI_TELLER_OF_TALES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nori, Teller of Tales: Whenever Nori attacks, target attacking creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NORI_TELLER_OF_TALES,
        "Nori, Teller of Tales",
        "{1}{R/W}",
        &["Dwarf", "Bard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::gain_keyword(Objects::Target(0), FirstStrike),
        )
        .with_text(
            "Whenever Nori attacks, target attacking creature gains first strike until end of turn.",
        ),
    )
}
