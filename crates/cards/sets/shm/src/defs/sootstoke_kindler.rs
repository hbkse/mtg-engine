use crate::ids::SOOTSTOKE_KINDLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sootstoke Kindler: Haste
// {T}: Target black or red creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOOTSTOKE_KINDLER,
        "Sootstoke Kindler",
        "{1}{B/R}",
        &["Elemental", "Shaman"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Black)
                    .color(Color::Red),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("{T}: Target black or red creature gains haste until end of turn."),
    )
}
