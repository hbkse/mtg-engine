use crate::helpers::*;
use crate::ids::GLOBAL_RUIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Global Ruin: Each player chooses from the lands they control a land of each basic land type, then sacrifices the rest.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLOBAL_RUIN, "Global Ruin", "{4}{W}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 101.4 / 608.2d (ruling): each player in turn chooses one
            // for each type; a land of several types may be chosen for any
            // or all of them.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::choose_one_of_each(
                    PlayerRef::ThatPlayer,
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by_that_player(),
                    each_basic_land_type(),
                )),
            }
            .named("chosen"),
            Effect::its_controller_sacrifices(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .other_than(Objects::named("chosen")),
            )),
        ]),
    )
}
