use crate::helpers::*;
use crate::ids::SHELTERED_BY_GHOSTS;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sheltered by Ghosts: Enchant creature you control
// When this Aura enters, exile target nonland permanent an opponent controls until this Aura leaves the battlefield.
// Enchanted creature gets +1/+0 and has lifelink and ward {2}. (Whenever enchanted creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SHELTERED_BY_GHOSTS,
        "Sheltered by Ghosts",
        "{1}{W}",
        creatures_you_control(),
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this Aura enters, exile target nonland permanent an opponent controls until this Aura leaves the battlefield."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Lifelink))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
}
