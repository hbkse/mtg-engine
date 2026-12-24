use crate::helpers::*;
use crate::ids::INKMOTH_NEXUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Inkmoth Nexus: {T}: Add {C}.
// {1}: This land becomes a 1/1 Phyrexian Blinkmoth artifact creature with flying and infect until end of turn. It's still a land. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::land(INKMOTH_NEXUS, "Inkmoth Nexus")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature, CardType::Artifact],
                        add_subtypes: vec!["Phyrexian".into(), "Blinkmoth".into()],
                        set_base_pt: Some((1, 1)),
                        add_abilities: vec![
                            Ability::Keyword(Keyword::Flying),
                            Ability::Keyword(Keyword::Infect),
                        ],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{1}: This land becomes a 1/1 Phyrexian Blinkmoth artifact creature with flying and infect until end of turn. It's still a land. (It deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)"),
        )
}
