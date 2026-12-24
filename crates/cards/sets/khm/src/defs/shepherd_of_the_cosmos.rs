use crate::helpers::*;
use crate::ids::SHEPHERD_OF_THE_COSMOS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Shepherd of the Cosmos: Flying
// When this creature enters, return target permanent card with mana value 2 or less from your graveyard to the battlefield.
// Foretell {3}{W} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHEPHERD_OF_THE_COSMOS,
        "Shepherd of the Cosmos",
        "{4}{W}{W}",
        &["Angel", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_control()
                    .max_mana_value(2),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("When this creature enters, return target permanent card with mana value 2 or less from your graveyard to the battlefield."),
    )
    .with_ability(Ability::foretell("{3}{W}"))
}
