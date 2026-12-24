use crate::ids::THE_NIPTON_LOTTERY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// The Nipton Lottery: Choose a creature at random. You gain control of that creature until end of turn. Untap it. It gains haste until end of turn. Then destroy all other creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_NIPTON_LOTTERY, "The Nipton Lottery", "{2}{B}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseAtRandom {
                among: Objects::Matching(ObjectFilter::creature()),
                filter: ObjectFilter::creature(),
                count: 1,
            }
            .named("chosen"),
            Effect::GainControl {
                what: Objects::named("chosen"),
                player: PlayerRef::Controller,
                until_end_of_turn: true,
            },
            Effect::Untap(Objects::named("chosen")),
            Effect::gain_keyword(Objects::named("chosen"), Keyword::Haste),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
