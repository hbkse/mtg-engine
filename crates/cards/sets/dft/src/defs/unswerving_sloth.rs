use crate::helpers::*;
use crate::ids::UNSWERVING_SLOTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Unswerving Sloth: Whenever this creature attacks while saddled, it gains indestructible until end of turn. Untap all creatures you control.
// Saddle 4 (Tap any number of other creatures you control with total power 4 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSWERVING_SLOTH,
        "Unswerving Sloth",
        "{3}{W}{W}",
        &["Sloth", "Mount"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ]),
        )
        .with_text("Whenever this creature attacks while saddled, it gains indestructible until end of turn. Untap all creatures you control."),
    )
    .with_ability(Ability::saddle(4))
}
