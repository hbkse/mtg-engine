use crate::ids::DANCING_SWORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Dancing Sword: Equipped creature gets +2/+1.
// When equipped creature dies, you may have this Equipment become a 2/1 Construct artifact creature with flying and ward {1}. If you do, it isn't an Equipment.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(DANCING_SWORD, "Dancing Sword", "{1}{W}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            lose_subtypes: vec!["Equipment".into()],
                            // Rule 205.1b: any other creature types are replaced.
                            set_subtypes: Some(vec!["Construct".into()]),
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Flying),
                                Ability::ward("{1}", 0),
                            ],
                            set_base_pt: Some((2, 1)),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    }),
                },
            )
            .with_text("When equipped creature dies, you may have this Equipment become a 2/1 Construct artifact creature with flying and ward {1}. If you do, it isn't an Equipment."),
        )
}
