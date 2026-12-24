use crate::helpers::*;
use crate::ids::ANGEL_OF_SANCTIONS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Angel of Sanctions: Flying
// When this creature enters, you may exile target nonland permanent an opponent controls until this creature leaves the battlefield.
// Embalm {5}{W} ({5}{W}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Angel with no mana cost. Embalm only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGEL_OF_SANCTIONS,
        "Angel of Sanctions",
        "{3}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Optional {
                effect: Box::new(Effect::Exile {
                    what: Objects::Target(0),
                    until_source_leaves: true,
                }),
            },
        )
        .with_text("When this creature enters, you may exile target nonland permanent an opponent controls until this creature leaves the battlefield."),
    )
    .with_ability(Ability::embalm("{5}{W}"))
}
