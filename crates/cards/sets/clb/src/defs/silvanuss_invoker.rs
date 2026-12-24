use crate::helpers::*;
use crate::ids::SILVANUSS_INVOKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Silvanus's Invoker: Conjure Elemental — {8}: Untap target land you control. It becomes an 8/8 Elemental creature with trample and haste until end of turn. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVANUSS_INVOKER, "Silvanus's Invoker", "{2}{G}", &["Dragon", "Druid"], 3, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{8}")],
                vec![land_you_control()],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: strings(&["Elemental"]),
                            set_base_pt: Some((8, 8)),
                            add_abilities: vec![
                                Ability::Keyword(Keyword::Trample),
                                Ability::Keyword(Keyword::Haste),
                            ],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("Conjure Elemental — {8}: Untap target land you control. It becomes an 8/8 Elemental creature with trample and haste until end of turn. It's still a land."),
        )
}
