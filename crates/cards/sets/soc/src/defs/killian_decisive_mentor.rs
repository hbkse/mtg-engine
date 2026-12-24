use crate::ids::KILLIAN_DECISIVE_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Killian, Decisive Mentor: Whenever an enchantment you control enters, tap up to one target creature and goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
// Whenever one or more creatures that are enchanted by an Aura you control attack, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILLIAN_DECISIVE_MENTOR,
        "Killian, Decisive Mentor",
        "{1}{W}{B}",
        &["Human", "Warlock"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            ),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::goad(Objects::Target(0)),
            ]),
        )
        .with_text("Whenever an enchantment you control enters, tap up to one target creature and goad it."),
    )
    .with_ability(
        Ability::triggered(
            // Whoever controls the creatures.
            Trigger::attack_with(
                Who::Any,
                ObjectFilter::creature()
                    .has_attached(ObjectFilter::permanent().subtype("Aura").you_control()),
                1,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures that are enchanted by an Aura you control attack, draw a card."),
    )
}
