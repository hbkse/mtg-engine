use crate::ids::MIND_FLAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mind Flayer: Dominate Monster — When this creature enters, gain control of target creature for as long as you control this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIND_FLAYER, "Mind Flayer", "{3}{U}{U}", &["Horror"], 3, 3)
    .with_ability(Ability::triggered(
        Trigger::this_enters(),
        vec![TargetSpec::creature()],
        Effect::ForAsLongAs {
            condition: ForAsLongAs::YouControlSource,
            effect: Box::new(Effect::GainControl {
                what: Objects::Target(0),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            }),
        },
    )
    .with_text("Dominate Monster — When this creature enters, gain control of target creature for as long as you control this creature."))
}
