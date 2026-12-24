use crate::ids::FIRE_ANTS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fire Ants: {T}: This creature deals 1 damage to each other creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRE_ANTS, "Fire Ants", "{2}{R}", &["Insect"], 2, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(
                    ObjectFilter::creature()
                        .without_keyword(Keyword::Flying)
                        .other(),
                ),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{T}: This creature deals 1 damage to each other creature without flying."),
    )
}
