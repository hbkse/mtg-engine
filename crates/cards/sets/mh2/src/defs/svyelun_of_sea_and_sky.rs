use crate::helpers::{control_at_least, self_static};
use crate::ids::SVYELUN_OF_SEA_AND_SKY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Svyelun of Sea and Sky: Svyelun has indestructible as long as you control at least two other Merfolk.
// Whenever Svyelun attacks, draw a card.
// Other Merfolk you control have ward {1}. (Whenever another Merfolk you control becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
pub fn card() -> CardDefinition {
    let other_merfolk = || ObjectFilter::permanent().subtype("Merfolk").other();
    CardDefinition::creature(
        SVYELUN_OF_SEA_AND_SKY,
        "Svyelun of Sea and Sky",
        "{1}{U}{U}",
        &["Merfolk", "God"],
        3,
        4,
    )
    .legendary()
    .with_ability(self_static(
        control_at_least(other_merfolk(), 2),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
        },
    ))
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::draw(1))
            .with_text("Whenever Svyelun attacks, draw a card."),
    )
    // Rule 702.21a.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: other_merfolk().you_control(),
        ability: Box::new(Ability::ward("{1}", 0)),
    }))
}
