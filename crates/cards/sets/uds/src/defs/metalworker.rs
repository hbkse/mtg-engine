use crate::helpers::*;
use crate::ids::METALWORKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Metalworker: {T}: Reveal any number of artifact cards in your hand. Add {C}{C} for each card revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(METALWORKER, "Metalworker", "{3}", &["Construct"], 1, 2)
        .also_type(CardType::Artifact)
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                reveal_any_number(ObjectFilter::card_in_hand().with_type(CardType::Artifact)),
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Colorless,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("revealed")),
                }),
                Effect::produce(ManaProduce::Per {
                    mana: ManaType::Colorless,
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .among(Objects::named("revealed")),
                }),
            ]),
        ))
}
