use crate::ids::MARCH_FROM_THE_TOMB;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec, Together};

// March from the Tomb: Return any number of target Ally creature cards with total mana value 8 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARCH_FROM_THE_TOMB, "March from the Tomb", "{3}{W}{B}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .subtype("Ally"),
            )
            .any_number()
            .together(Together::TotalManaValueAtMost(Amount::Fixed(8))),
        ],
        Effect::put_onto_battlefield(Objects::EachTarget),
    )
}
