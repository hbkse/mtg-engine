use crate::ids::RUSTING_GOLEM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;

// Rusting Golem: Fading 5 (This creature enters with five fade counters on it. At the beginning of your upkeep, remove a fade counter from it. If you can't, sacrifice it.)
// Rusting Golem's power and toughness are each equal to the number of fade counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSTING_GOLEM, "Rusting Golem", "{4}", &["Golem"], 0, 0)
        .also_type(CardType::Artifact)
        .star_pt(true, true)
        .fading(5)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: Amount::fade_counters(),
                toughness: Amount::fade_counters(),
            },
        ))
}
