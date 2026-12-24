use crate::helpers::*;
use crate::ids::FORTUNATE_FEW;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Fortunate Few: Choose a nonland permanent you don't control, then each other player chooses a nonland permanent they don't control that hasn't been chosen this way. Destroy all other nonland permanents.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORTUNATE_FEW, "Fortunate Few", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                nonland_permanent().opponent_controls(),
                1,
            )
            .named("chosen"),
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(
                    Effect::choose_objects(
                        PlayerRef::ThatPlayer,
                        nonland_permanent()
                            .except(ObjectFilter::permanent().controlled_by_that_player())
                            .other_than(Objects::named("chosen")),
                        1,
                    )
                    .joining("chosen"),
                ),
            },
            Effect::Destroy(Objects::Matching(
                nonland_permanent().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
