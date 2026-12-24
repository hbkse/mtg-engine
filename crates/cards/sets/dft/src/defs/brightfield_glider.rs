use crate::ids::BRIGHTFIELD_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brightfield Glider: Vigilance
// Whenever this creature attacks while saddled, it gets +1/+2 and gains flying until end of turn.
// Saddle 3 (Tap any number of other creatures you control with total power 3 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIGHTFIELD_GLIDER,
        "Brightfield Glider",
        "{W}",
        &["Possum", "Mount"],
        1,
        1,
    )
    .with_ability(Ability::Keyword(Keyword::Vigilance))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 2),
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .with_text("Whenever this creature attacks while saddled, it gets +1/+2 and gains flying until end of turn."),
    )
    .with_ability(Ability::saddle(3))
}
