use crate::helpers::*;
use crate::ids::SHELL_SKULKIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shell Skulkin: {3}: Target blue creature gains shroud until end of turn. (It can't be the target of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHELL_SKULKIN, "Shell Skulkin", "{4}", &["Scarecrow"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::Blue),
                )],
                Effect::gain_keyword(Objects::Target(0), Keyword::Shroud),
            )
            .with_text("{3}: Target blue creature gains shroud until end of turn."),
        )
}
