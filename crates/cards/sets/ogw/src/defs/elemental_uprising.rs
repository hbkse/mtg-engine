use crate::helpers::*;
use crate::ids::ELEMENTAL_UPRISING;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Elemental Uprising: Target land you control becomes a 4/4 Elemental creature with haste until end of turn. It's still a land. It must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELEMENTAL_UPRISING, "Elemental Uprising", "{1}{G}").spell(
        vec![land_you_control()],
        Effect::seq(vec![
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Elemental".into()],
                    set_base_pt: Some((4, 4)),
                    add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                    ..Default::default()
                }),
            ),
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        ]),
    )
}
