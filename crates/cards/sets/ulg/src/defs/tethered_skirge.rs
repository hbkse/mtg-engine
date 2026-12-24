use crate::helpers::*;
use crate::ids::TETHERED_SKIRGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Tethered Skirge: Flying
// Whenever this creature becomes the target of a spell or ability, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TETHERED_SKIRGE,
        "Tethered Skirge",
        "{2}{B}",
        &["Phyrexian", "Imp"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            lose(1, PlayerRef::Controller),
        )
        .with_text(
            "Whenever this creature becomes the target of a spell or ability, you lose 1 life.",
        ),
    )
}
