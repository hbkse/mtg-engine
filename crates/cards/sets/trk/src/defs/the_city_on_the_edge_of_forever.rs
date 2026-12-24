use crate::helpers::*;
use crate::ids::THE_CITY_ON_THE_EDGE_OF_FOREVER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The City on the Edge of Forever: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — All artifacts and creatures phase out. Create a 0/1 white Human creature token with "Permanents can't phase in." (Treat phased-out permanents and anything attached to them as though they don't exist.)
// II — You draw two cards and each player loses 2 life.
// III — Sacrifice a creature token. If you do, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_CITY_ON_THE_EDGE_OF_FOREVER,
        "The City on the Edge of Forever",
        "{3}{W}{B}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                // Rule 702.26b.
                Effect::phase_out(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Creature),
                )),
                Effect::create_tokens(token("trk", token_ids::HUMAN_0_1_WHITE), 1),
            ]),
        )
        .with_text("I — All artifacts and creatures phase out. Create a 0/1 white Human creature token with \"Permanents can't phase in.\""),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::EachPlayer)]),
        )
        .with_text("II — You draw two cards and each player loses 2 life."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: creatures_you_control().token(true),
                    count: Amount::Fixed(1),
                },
                Effect::when(Condition::YouSacrificedThisWay, Effect::gain_life(5)),
            ]),
        )
        .with_text("III — Sacrifice a creature token. If you do, you gain 5 life."),
    )
}
