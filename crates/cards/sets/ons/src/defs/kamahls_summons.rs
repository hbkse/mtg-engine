use crate::helpers::*;
use crate::ids::KAMAHLS_SUMMONS;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kamahl's Summons: Each player may reveal any number of creature cards from their hand. Then each player creates a 2/2 green Bear creature token for each card they revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAMAHLS_SUMMONS, "Kamahl's Summons", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Creature)
                        .owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::Reveal(Objects::named("chosen")),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::create_tokens_for(
                    PlayerRef::ThatPlayer,
                    token("ons", token_ids::BEAR_2_2_GREEN),
                    count(
                        ObjectFilter::card_in_hand()
                            .among(Objects::named("chosen"))
                            .owned_by(ControllerFilter::ThatPlayer),
                    ),
                )),
            },
        ]),
    )
}
