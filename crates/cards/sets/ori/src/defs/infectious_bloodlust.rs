use crate::ids::INFECTIOUS_BLOODLUST;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Infectious Bloodlust: Enchant creature
// Enchanted creature gets +2/+1, has haste, and attacks each combat if able.
// When enchanted creature dies, you may search your library for a card named Infectious Bloodlust, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        INFECTIOUS_BLOODLUST,
        "Infectious Bloodlust",
        "{1}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::Optional {
                // Rule 701.23a: search, reveal, then shuffle.
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().named("Infectious Bloodlust"),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::Hand,
                }),
            },
        )
        .with_text("When enchanted creature dies, you may search your library for a card named Infectious Bloodlust, reveal it, put it into your hand, then shuffle."),
    )
}
