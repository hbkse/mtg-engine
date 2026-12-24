use crate::ids::KARN_LEGACY_REFORGED;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Karn, Legacy Reforged: Karn's power and toughness are each equal to the greatest mana value among artifacts you control.
// At the beginning of your upkeep, add {C} for each artifact you control. This mana can't be spent to cast nonartifact spells. Until end of turn, you don't lose this mana as steps and phases end.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    let greatest = || Amount::Aggregate {
        over: Objects::Matching(artifacts()),
        what: Aggregate::GreatestManaValue,
    };
    CardDefinition::creature(KARN_LEGACY_REFORGED, "Karn, Legacy Reforged", "{5}", &["Golem"], 0, 0)
        .legendary()
        .also_type(CardType::Artifact)
        .star_pt(true, true)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: greatest(),
            toughness: greatest(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // Rule 106.6: not nonartifact spells (abilities and other
                // costs are fine).
                Effect::ProduceMana {
                    mana: ManaProduce::Per {
                        mana: ManaType::Colorless,
                        filter: artifacts(),
                    },
                    restriction: Some(ManaRestriction::cant_cast_nonartifact_spells()),
                    rider: None,
                    persistent: true,
                },
            )
            .with_text("At the beginning of your upkeep, add {C} for each artifact you control. This mana can't be spent to cast nonartifact spells. Until end of turn, you don't lose this mana as steps and phases end."),
        )
}
