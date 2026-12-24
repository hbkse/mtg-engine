use crate::helpers::*;
use crate::ids::SKY_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sky Weaver: {2}: Target white or black creature gains flying until end of turn. (It can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKY_WEAVER,
        "Sky Weaver",
        "{1}{U}",
        &["Metathran", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::White)
                    .color(Color::Black),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{2}: Target white or black creature gains flying until end of turn."),
    )
}
