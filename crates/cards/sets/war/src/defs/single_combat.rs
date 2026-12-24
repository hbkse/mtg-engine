use crate::helpers::*;
use crate::ids::SINGLE_COMBAT;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Single Combat: Each player chooses a creature or planeswalker they control, then sacrifices the rest. Players can't cast creature or planeswalker spells until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SINGLE_COMBAT, "Single Combat", "{3}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: creature_or_planeswalker().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            // Each player sacrifices the rest of theirs (701.21a).
            Effect::its_controller_sacrifices(Objects::Matching(
                creature_or_planeswalker().other_than(Objects::named("chosen")),
            )),
            Effect::UntilEndOfYourNextTurn(Box::new(Effect::player_gets(
                PlayerRef::EachPlayer,
                StaticAbility::CantCast {
                    spells: ObjectFilter::spell()
                        .any_type(&[CardType::Creature, CardType::Planeswalker]),
                    casters: Who::You,
                },
            ))),
        ]),
    )
}
