use crate::ids::HOBBLE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Hobble: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature can't attack.
// Enchanted creature can't block if it's black.
pub fn card() -> CardDefinition {
    CardDefinition::aura(HOBBLE, "Hobble", "{2}{W}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
                .with_text("When this Aura enters, draw a card."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantAttack,
        }))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached().color(Color::Black),
            restriction: Restriction::CantBlock,
        }))
}
