use crate::helpers::*;
use crate::ids::DAXOSS_TORMENT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Daxos's Torment: Constellation — Whenever this enchantment or another enchantment you control enters, this enchantment becomes a 5/5 Demon creature with flying and haste in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DAXOSS_TORMENT, "Daxos's Torment", "{3}{B}").with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![],
            Effect::until_end_of_turn(
                Objects::This,
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Demon".into()],
                    set_base_pt: Some((5, 5)),
                    add_abilities: vec![
                        Ability::Keyword(Keyword::Flying),
                        Ability::Keyword(Keyword::Haste),
                    ],
                    ..Default::default()
                }),
            ),
        )
        .with_text("Constellation — Whenever this enchantment or another enchantment you control enters, this enchantment becomes a 5/5 Demon creature with flying and haste in addition to its other types until end of turn."),
    )
}
