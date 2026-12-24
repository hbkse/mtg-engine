use crate::ids::TAKE_FLIGHT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Take Flight: Enchant creature
// Enchanted creature gets +1/+0 and has flying and "Whenever this creature attacks, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TAKE_FLIGHT,
        "Take Flight",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::when_attacks(Effect::draw(1))
                .with_text("Whenever this creature attacks, draw a card."),
        ),
    }))
}
