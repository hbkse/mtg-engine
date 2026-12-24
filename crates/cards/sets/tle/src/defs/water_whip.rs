use crate::ids::WATER_WHIP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Water Whip: As an additional cost to cast this spell, waterbend {5}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Return up to two target creatures to their owners' hands. Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WATER_WHIP, "Water Whip", "{U}{U}")
        .with_subtypes(&["Lesson"])
        .with_ability(Ability::AdditionalCost(Cost::waterbend("{5}")))
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::EachTarget),
                Effect::draw(2),
            ]),
        )
}
