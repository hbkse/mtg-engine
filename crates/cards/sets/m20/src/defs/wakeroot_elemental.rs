use crate::helpers::*;
use crate::ids::WAKEROOT_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Wakeroot Elemental: {G}{G}{G}{G}{G}: Untap target land you control. It becomes a 5/5 Elemental creature with haste. It's still a land. (This effect lasts as long as that land remains on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAKEROOT_ELEMENTAL,
        "Wakeroot Elemental",
        "{4}{G}{G}",
        &["Elemental"],
        5,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}{G}{G}{G}{G}")],
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                // Rule 611.2a: no duration, so it lasts indefinitely.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Elemental".into()],
                        set_base_pt: Some((5, 5)),
                        add_abilities: vec![Ability::Keyword(Haste)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{G}{G}{G}{G}{G}: Untap target land you control. It becomes a 5/5 Elemental creature with haste. It's still a land."),
    )
}
