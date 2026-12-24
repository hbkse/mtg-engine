use crate::helpers::*;
use crate::ids::CREATIVE_OUTBURST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Creative Outburst: Creative Outburst deals 5 damage to any target. Look at the top five cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order.
// {U/R}{U/R}, Discard this card: Create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CREATIVE_OUTBURST, "Creative Outburst", "{3}{U}{U}{R}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{U/R}{U/R}"), Cost::DiscardThis],
                vec![],
                Effect::create_tokens(token("stx", token_ids::TREASURE), 1),
            )
            .with_text("{U/R}{U/R}, Discard this card: Create a Treasure token."),
        )
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(5, 0),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(5),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            ]),
        )
}
