use crate::helpers::*;
use crate::ids::SOULSTONE_SANCTUARY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::state::ContinuousEffectKind;

// Soulstone Sanctuary: {T}: Add {C}. {4}: This land becomes a 3/3 creature with vigilance and all creature types. It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(SOULSTONE_SANCTUARY, "Soulstone Sanctuary")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::Continuous {
                what: Objects::This,
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    add_types: vec![Creature],
                    set_base_pt: Some((3, 3)),
                    all_creature_types: true,
                    add_abilities: vec![Ability::Keyword(Vigilance)],
                    ..Default::default()
                }),
                until_end_of_turn: false,
            },
        ).with_text("{4}: This land becomes a 3/3 creature with vigilance and all creature types. It's still a land."))
}
