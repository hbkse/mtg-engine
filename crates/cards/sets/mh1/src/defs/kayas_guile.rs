use crate::helpers::*;
use crate::ids::KAYAS_GUILE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kaya's Guile: Choose two —
// • Each opponent sacrifices a creature of their choice.
// • Exile all opponents' graveyards.
// • Create a 1/1 white and black Spirit creature token with flying.
// • You gain 4 life.
// Entwine {3} (Choose all if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(KAYAS_GUILE, "Kaya's Guile", "{1}{W}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                ),
                (
                    vec![],
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_graveyard().opponent_controls(),
                    )),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("mh1", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
                ),
                (vec![], Effect::gain_life(4)),
            ],
        )
        .with_ability(Ability::entwine("{3}"))
}
