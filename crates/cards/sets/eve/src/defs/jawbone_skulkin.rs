use crate::helpers::*;
use crate::ids::JAWBONE_SKULKIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jawbone Skulkin: {2}: Target red creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JAWBONE_SKULKIN,
        "Jawbone Skulkin",
        "{1}",
        &["Scarecrow"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Red),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{2}: Target red creature gains haste until end of turn."),
    )
}
