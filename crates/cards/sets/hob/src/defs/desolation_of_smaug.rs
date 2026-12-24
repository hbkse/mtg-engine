use crate::ids::DESOLATION_OF_SMAUG;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Desolation of Smaug: Desolation of Smaug deals 3 damage to each non-Dragon creature.
// Add four mana in any combination of colors. Spend this mana only to cast Dragon spells.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESOLATION_OF_SMAUG, "Desolation of Smaug", "{2}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().not_subtype("Dragon")),
                amount: Amount::Fixed(3),
            },
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(4)),
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell().subtype("Dragon")),
                    ..Default::default()
                }),
                rider: None,
                persistent: false,
            },
        ]),
    )
}
