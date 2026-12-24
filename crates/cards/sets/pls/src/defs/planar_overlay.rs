use crate::helpers::*;
use crate::ids::PLANAR_OVERLAY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Planar Overlay: Each player chooses a land they control of each basic land type. Return those lands to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANAR_OVERLAY, "Planar Overlay", "{2}{U}").spell(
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
            Effect::ReturnToHand(Objects::named("chosen")),
        ]),
    )
}
