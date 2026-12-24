use crate::helpers::*;
use crate::ids::CHARMED_CLOTHIER;
use crate::token_ids::ROYAL;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Charmed Clothier: Flying
// When this creature enters, create a Royal Role token attached to another target creature you control. (If you control another Role on it, put that one into the graveyard. Enchanted creature gets +1/+1 and has ward {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHARMED_CLOTHIER,
        "Charmed Clothier",
        "{4}{W}",
        &["Faerie", "Advisor"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control().other())],
            create_role(ROYAL, Objects::Target(0)),
        )
        .with_text("When this creature enters, create a Royal Role token attached to another target creature you control."),
    )
}
