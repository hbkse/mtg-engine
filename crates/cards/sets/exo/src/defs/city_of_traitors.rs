use crate::helpers::*;
use crate::ids::CITY_OF_TRAITORS;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// City of Traitors: When you play another land, sacrifice this land.
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(CITY_OF_TRAITORS, "City of Traitors")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .object(ObjectFilter::permanent().other()),
                ),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When you play another land, sacrifice this land."),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        ))
}
