use crate::ids::GUILDSWORN_PROWLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Guildsworn Prowler: Deathtouch
// When this creature dies, if it wasn't blocking, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUILDSWORN_PROWLER,
        "Guildsworn Prowler",
        "{1}{B}",
        &["Tiefling", "Rogue", "Assassin"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        // Rule 603.10a: judged as it last existed on the battlefield.
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().is_blocking(),
            })),
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature dies, if it wasn't blocking, draw a card."),
    )
}
