use crate::ids::FIRE_PROPHECY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fire Prophecy: Fire Prophecy deals 3 damage to target creature. You may put a card from your hand on the bottom of your library. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRE_PROPHECY, "Fire Prophecy", "{1}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::card_in_hand().you_control(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutIntoLibrary {
                what: Objects::named("chosen"),
                position: LibraryPosition::Bottom,
            }
            .named("put away"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("put away"),
                    n: 1,
                },
                Effect::draw(1),
            ),
        ]),
    )
}
