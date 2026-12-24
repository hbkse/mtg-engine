use crate::ids::MARCH_OF_OTHERWORLDLY_LIGHT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// March of Otherworldly Light: As an additional cost to cast this spell, you may exile any number of white cards from your hand. This spell costs {2} less to cast for each card exiled this way.
// Exile target artifact, creature, or enchantment with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        MARCH_OF_OTHERWORLDLY_LIGHT,
        "March of Otherworldly Light",
        "{X}{W}",
    )
    // Rules 601.2b / 601.2f: the cards exiled reduce the total cost (X
    // included, never the {W}).
    .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
        filter: ObjectFilter::card_in_hand().you_own().color(Color::White),
        together: vec![],
    }))
    .with_ability(Ability::CostsLessBy(Amount::Scaled(
        Box::new(Amount::Aggregate {
            over: Objects::PaidForCost,
            what: Aggregate::Count,
        }),
        2,
    )))
    .spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent()
                .any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                ])
                .max_mana_value_amount(Amount::X),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
