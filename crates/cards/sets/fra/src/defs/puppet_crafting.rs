use crate::helpers::*;
use crate::ids::PUPPET_CRAFTING;
use mtg_engine_core::ability::{Ability, ActivatedAbility, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Puppet Crafting: Enchant artifact or non-Aura enchantment
// Enchanted permanent is a Construct creature with base power and toughness 5/5 in addition to its other types.
// {4}{G}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PUPPET_CRAFTING,
        "Puppet Crafting",
        "{1}{G}",
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(CardType::Artifact),
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .not_subtype("Aura"),
        ]),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: vec!["Construct".into()],
            set_base_pt: Some((5, 5)),
            ..Default::default()
        },
    }))
    .with_ability(
        // Rule 113.6: an ability that says it works from the graveyard.
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            ..ActivatedAbility::new(
                vec![mana("{4}{G}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
        })
        .with_text("{4}{G}: Return this card from your graveyard to your hand."),
    )
}
