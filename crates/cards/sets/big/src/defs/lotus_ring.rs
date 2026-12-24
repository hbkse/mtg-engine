use crate::ids::LOTUS_RING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Lotus Ring: Indestructible
// Equipped creature gets +3/+3 and has vigilance and "{T}, Sacrifice this creature: Add three mana of any one color."
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LOTUS_RING, "Lotus Ring", "{3}", "{3}")
        .with_keywords(&[Keyword::Indestructible])
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(3),
        }))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Activated(ActivatedAbility {
                mana_ability: true,
                ..ActivatedAbility::new(
                    vec![Cost::Tap, Cost::SacrificeThis],
                    vec![],
                    Effect::produce(ManaProduce::Choice {
                        options: Color::ALL
                            .iter()
                            .map(|c| ManaType::from_color(*c))
                            .collect(),
                        count: 3,
                    }),
                )
            })),
        }))
}
