use crate::ids::THE_IRENCRAG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// The Irencrag: {T}: Add {C}.
// Whenever a legendary creature you control enters, you may have The Irencrag become a legendary Equipment artifact named Everflame, Heroes' Legacy. If you do, it gains equip {3} and "Equipped creature gets +3/+3" and loses all other abilities.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_IRENCRAG, "The Irencrag", "{2}")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::creature()
                        .supertype(Supertype::Legendary)
                        .you_control(),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_name: Some("Everflame, Heroes' Legacy".to_string()),
                            add_subtypes: vec!["Equipment".to_string()],
                            add_supertypes: vec![Supertype::Legendary],
                            lose_all_abilities: true,
                            add_abilities: vec![
                                Ability::equip("{3}"),
                                Ability::anthem(ObjectFilter::attached(), 3, 3),
                            ],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    }),
                },
            )
            .with_text("Whenever a legendary creature you control enters, you may have The Irencrag become a legendary Equipment artifact named Everflame, Heroes' Legacy. If you do, it gains equip {3} and \"Equipped creature gets +3/+3\" and loses all other abilities."),
        )
}
