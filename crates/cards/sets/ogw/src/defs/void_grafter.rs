use crate::helpers::*;
use crate::ids::VOID_GRAFTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Void Grafter: Devoid (This card has no color.)
// Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, another target creature you control gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VOID_GRAFTER, "Void Grafter", "{1}{G}{U}", &["Eldrazi", "Drone"], 2, 4)
        .devoid()
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control().other())],
                Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            )
            .with_text("When this creature enters, another target creature you control gains hexproof until end of turn."),
        )
}
