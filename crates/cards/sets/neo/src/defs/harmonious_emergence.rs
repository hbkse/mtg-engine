use crate::ids::HARMONIOUS_EMERGENCE;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Harmonious Emergence: Enchant land you control
// Enchanted land is a 4/5 green Spirit creature with vigilance and haste. It's still a land.
// If enchanted land would be destroyed, instead sacrifice this Aura and that land gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        HARMONIOUS_EMERGENCE,
        "Harmonious Emergence",
        "{3}{G}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: vec!["Spirit".to_string()],
            set_colors: Some(vec![Color::Green]),
            set_base_pt: Some((4, 5)),
            add_abilities: vec![
                Ability::Keyword(Keyword::Vigilance),
                Ability::Keyword(Keyword::Haste),
            ],
            ..Default::default()
        },
    }))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Destroyed {
            what: ObjectFilter::attached(),
        },
        instead: Instead::Effect(Box::new(Effect::seq(vec![
            Effect::sacrifice(Objects::This),
            Effect::gain_keyword(Objects::Triggering, Keyword::Indestructible),
        ]))),
    }))
}
