use crate::helpers::*;
use crate::ids::SZATS_WILL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Szat's Will: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Each opponent sacrifices a creature they control with the greatest power.
// • Exile all opponents' graveyards, then create X 0/1 black Thrull creature tokens, where X is the greatest power among creature cards exiled this way.
pub fn card() -> CardDefinition {
    let opponents_graveyards =
        || ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent);
    CardDefinition::instant(SZATS_WILL, "Szat's Will", "{4}{B}")
        .modal(vec![
            (
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature().greatest_power_among_its_controllers(),
                    count: Amount::Fixed(1),
                },
            ),
            (
                vec![],
                Effect::seq(vec![
                    // The ruling: their powers as they were in the graveyard.
                    Effect::call_amount(
                        "greatest power",
                        Amount::Aggregate {
                            over: Objects::Matching(
                                opponents_graveyards().with_type(CardType::Creature),
                            ),
                            what: Aggregate::GreatestPower,
                        },
                    ),
                    Effect::exile(Objects::Matching(opponents_graveyards())),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("cmr", token_ids::THRULL_0_1_BLACK),
                        Amount::named("greatest power"),
                    ),
                ]),
            ),
        ])
        // Rules 700.2d / 601.2b: judged as the modes are chosen, while the
        // spell is being cast.
        .choosing_more_if(
            control_at_least(ObjectFilter::permanent().commander(), 1),
            1,
            2,
        )
}
