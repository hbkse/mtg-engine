use crate::helpers::*;
use crate::ids::MOBILIZED_DISTRICT;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Mobilized District: {T}: Add {C}.
// {4}: This land becomes a 3/3 Citizen creature with vigilance until end of turn. It's still a land. This ability costs {1} less to activate for each legendary creature and planeswalker you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(MOBILIZED_DISTRICT, "Mobilized District")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(count(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .with(Predicate::Supertype(vec![mtg_engine_core::card::Supertype::Legendary]))
                        .you_control(),
                )),
                ..ActivatedAbility::new(
                    vec![mana("{4}")],
                    vec![],
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: strings(&["Citizen"]),
                            set_base_pt: Some((3, 3)),
                            add_abilities: vec![Ability::Keyword(Keyword::Vigilance)],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                )
            })
            .with_text("{4}: This land becomes a 3/3 Citizen creature with vigilance until end of turn. It's still a land. This ability costs {1} less to activate for each legendary creature and planeswalker you control."),
        )
}
