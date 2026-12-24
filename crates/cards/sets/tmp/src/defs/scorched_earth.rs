use crate::ids::SCORCHED_EARTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scorched Earth: As an additional cost to cast this spell, discard X land cards.
// Destroy X target lands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCORCHED_EARTH, "Scorched Earth", "{X}{R}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardXMatching(
            ObjectFilter::card_in_hand().with_type(CardType::Land),
        )))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .exactly(Amount::X),
            ],
            Effect::Destroy(Objects::EachTarget),
        )
}
