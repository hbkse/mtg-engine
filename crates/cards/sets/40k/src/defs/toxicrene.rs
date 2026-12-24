use crate::helpers::*;
use crate::ids::TOXICRENE;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Deathtouch, Reach},
    StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Toxicrene: Reach, deathtouch
// Hypertoxic Miasma — All lands have "{T}: Add one mana of any color" and lose all other abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOXICRENE, "Toxicrene", "{3}{G}", &["Tyranid"], 2, 4)
        .with_keywords(&[Reach, Deathtouch])
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                add_abilities: vec![mana_ability(
                    vec![Cost::Tap],
                    Effect::produce(ManaProduce::Choice {
                        options: all_colors(),
                        count: 1,
                    }),
                )],
                ..Default::default()
            },
        }))
}
