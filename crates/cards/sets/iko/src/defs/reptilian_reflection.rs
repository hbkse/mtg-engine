use crate::helpers::*;
use crate::ids::REPTILIAN_REFLECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Reptilian Reflection: Whenever you cycle a card, you may have this enchantment become a 5/4 Dinosaur creature with trample and haste in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REPTILIAN_REFLECTION, "Reptilian Reflection", "{2}{R}")
    .with_ability(Ability::triggered(
        you_cycle(),
        vec![],
        Effect::Optional {
            effect: Box::new(Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Dinosaur".into()],
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Trample),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    set_base_pt: Some((5, 4)),
                    ..Default::default()
                }),
            )),
        },
    )
    .with_text("Whenever you cycle a card, you may have this enchantment become a 5/4 Dinosaur creature with trample and haste in addition to its other types until end of turn."))
}
