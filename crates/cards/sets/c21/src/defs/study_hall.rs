use crate::helpers::*;
use crate::ids::STUDY_HALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Study Hall: {T}: Add {C}.
// {1}, {T}: Add one mana of any color. When you spend this mana to cast your commander, scry X, where X is the number of times it's been cast from the command zone this game.
pub fn card() -> CardDefinition {
    let your_commander = || ObjectFilter::spell().commander().you_own();
    let times_its_been_cast = Amount::CountEvents {
        event: EventFilter::cast(Who::Any, your_commander().same_card_as(Objects::Triggering))
            .from(FilterZone::Command),
        window: Window::ThisGame,
    };
    CardDefinition::land(STUDY_HALL, "Study Hall")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
        ]))))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                },
                restriction: None,
                rider: Some(ManaRider::WhenSpent {
                    spells: your_commander(),
                    effect: Box::new(Effect::scry(times_its_been_cast)),
                    on_ability: None,
                    this_turn: false,
                }),
                persistent: false,
            },
        ))
}
