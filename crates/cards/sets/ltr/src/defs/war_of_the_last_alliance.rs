use crate::helpers::*;
use crate::ids::WAR_OF_THE_LAST_ALLIANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// War of the Last Alliance: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle.
// III — Creatures you control gain double strike until end of turn. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::saga(WAR_OF_THE_LAST_ALLIANCE, "War of the Last Alliance", "{3}{W}")
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .supertype(Supertype::Legendary),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("I, II — Search your library for a legendary creature card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::DoubleStrike,
                ),
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("III — Creatures you control gain double strike until end of turn. The Ring tempts you."),
    )
}
