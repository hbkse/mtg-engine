use crate::ids::SICARIAN_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Sicarian Infiltrator: Flash
// Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Benediction of the Omnissiah — When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SICARIAN_INFILTRATOR,
        "Sicarian Infiltrator",
        "{2}{U}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flash])
    .squad("{2}")
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("Benediction of the Omnissiah — When this creature enters, draw a card."),
    )
}
