use crate::helpers::*;
use crate::ids::GIANT_BEAVER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Giant Beaver: Vigilance
// Whenever this creature attacks while saddled, put a +1/+1 counter on target creature that saddled it this turn.
// Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GIANT_BEAVER,
        "Giant Beaver",
        "{3}{G}",
        &["Beaver", "Mount"],
        4,
        4,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![TargetSpec::object(ObjectFilter::creature().saddled_source())],
            plus_counter(0),
        )
        .with_text("Whenever this creature attacks while saddled, put a +1/+1 counter on target creature that saddled it this turn."),
    )
    .with_ability(Ability::saddle(3))
}
