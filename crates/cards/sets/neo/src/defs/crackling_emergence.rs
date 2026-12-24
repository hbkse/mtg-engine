use crate::ids::CRACKLING_EMERGENCE;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crackling Emergence: Enchant land you control
// Enchanted land is a 3/3 red Spirit creature with haste. It's still a land.
// If enchanted land would be destroyed, instead sacrifice this Aura and that land gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CRACKLING_EMERGENCE,
        "Crackling Emergence",
        "{1}{R}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            add_subtypes: vec!["Spirit".to_string()],
            set_colors: Some(vec![Color::Red]),
            set_base_pt: Some((3, 3)),
            add_abilities: vec![Ability::Keyword(Keyword::Haste)],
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
