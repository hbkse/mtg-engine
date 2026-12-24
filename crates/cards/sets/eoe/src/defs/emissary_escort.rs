use crate::ids::EMISSARY_ESCORT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

// Emissary Escort: This creature gets +X/+0, where X is the greatest mana value among other artifacts you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMISSARY_ESCORT,
        "Emissary Escort",
        "{1}{U}",
        &["Robot", "Soldier"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            what: Aggregate::GreatestManaValue,
        },
        toughness: Amount::Fixed(0),
    }))
}
