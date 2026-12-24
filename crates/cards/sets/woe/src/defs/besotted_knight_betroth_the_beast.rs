use crate::helpers::*;
use crate::ids::BESOTTED_KNIGHT_BETROTH_THE_BEAST;
use crate::token_ids::ROYAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Besotted Knight: (no rules text)
// // Betroth the Beast: Create a Royal Role token attached to target creature you control. (Enchanted creature gets +1/+1 and has ward {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BESOTTED_KNIGHT_BETROTH_THE_BEAST,
        "Besotted Knight",
        "{3}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .with_adventure(
        CardDefinition::sorcery(
            BESOTTED_KNIGHT_BETROTH_THE_BEAST,
            "Betroth the Beast",
            "{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            create_role(ROYAL, Objects::Target(0)),
        ),
    )
}
