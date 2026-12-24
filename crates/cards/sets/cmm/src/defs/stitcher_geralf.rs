use crate::helpers::*;
use crate::ids::STITCHER_GERALF;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Stitcher Geralf: {2}{U}, {T}: Each player mills three cards. Exile up to two creature cards put into graveyards this way. Create an X/X blue Zombie creature token, where X is the total power of the cards exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STITCHER_GERALF, "Stitcher Geralf", "{3}{U}{U}", &["Human", "Wizard"], 3, 4)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                // Only the ones that went to a graveyard (the ruling).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("exiled"),
                Effect::sized_tokens(
                    token("c14", token_ids::ZOMBIE_X_X_BLUE),
                    Amount::Fixed(1),
                    Amount::Aggregate {
                        over: Objects::named("exiled"),
                        what: Aggregate::TotalPower,
                    },
                ),
            ]),
        )
        .with_text("{2}{U}, {T}: Each player mills three cards. Exile up to two creature cards put into graveyards this way. Create an X/X blue Zombie creature token, where X is the total power of the cards exiled this way."),
    )
}
