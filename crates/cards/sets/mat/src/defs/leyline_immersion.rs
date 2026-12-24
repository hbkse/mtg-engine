use crate::ids::LEYLINE_IMMERSION;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Leyline Immersion: Enchant legendary creature
// Enchanted creature has ward {2} and "{T}: Add five mana in any combination of colors. Spend this mana only to cast spells."
pub fn card() -> CardDefinition {
    // Rule 605.1a: a mana ability; 106.6: the restriction.
    let five_mana = Ability::Activated(ActivatedAbility {
        mana_ability: true,
        ..ActivatedAbility::new(
            vec![Cost::Tap],
            vec![],
            Effect::ProduceMana {
                mana: ManaProduce::any_combination(Amount::Fixed(5)),
                restriction: Some(ManaRestriction {
                    spells: Some(ObjectFilter::spell()),
                    ..ManaRestriction::default()
                }),
                rider: None,
                persistent: false,
            },
        )
    });
    CardDefinition::aura(
        LEYLINE_IMMERSION,
        "Leyline Immersion",
        "{3}{G}",
        ObjectFilter::creature().supertype(Supertype::Legendary),
    )
    // Rule 613.1f.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(five_mana),
    }))
}
