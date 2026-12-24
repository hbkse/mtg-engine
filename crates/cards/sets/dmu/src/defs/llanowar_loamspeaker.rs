use crate::helpers::*;
use crate::ids::LLANOWAR_LOAMSPEAKER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Llanowar Loamspeaker: {T}: Add one mana of any color.
// {T}: Target land you control becomes a 3/3 Elemental creature with haste until end of turn. It's still a land. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_LOAMSPEAKER,
        "Llanowar Loamspeaker",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![land_you_control()],
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".to_string()],
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
        })
        .with_text("{T}: Target land you control becomes a 3/3 Elemental creature with haste until end of turn. It's still a land. Activate only as a sorcery."),
    )
}
