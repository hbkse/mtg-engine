use crate::ids::GLORIOUS_PROTECTOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Glorious Protector: Flash
// Flying
// When this creature enters, you may exile any number of non-Angel creatures you control until this creature leaves the battlefield.
// Foretell {2}{W}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLORIOUS_PROTECTOR,
        "Glorious Protector",
        "{2}{W}{W}",
        &["Angel", "Cleric"],
        3,
        4,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::creature().you_control().not_subtype("Angel"),
            ).named("chosen"),
            Effect::Exile {
                what: Objects::named("chosen"),
                until_source_leaves: true,
            },
        ]))
        .with_text("When this creature enters, you may exile any number of non-Angel creatures you control until this creature leaves the battlefield."),
    )
    .with_ability(Ability::foretell("{2}{W}"))
}
