use crate::helpers::*;
use crate::ids::TEVAL_THE_BALANCED_SCALE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Teval, the Balanced Scale: Flying
// Whenever Teval attacks, mill three cards. Then you may return a land card from your graveyard to the battlefield tapped.
// Whenever one or more cards leave your graveyard, create a 2/2 black Zombie Druid creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEVAL_THE_BALANCED_SCALE, "Teval, the Balanced Scale", "{1}{B}{G}{U}", &["Spirit", "Dragon"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard().with_type(CardType::Land),
                        min: 0,
                        max: 1,
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("Whenever Teval attacks, mill three cards. Then you may return a land card from your graveyard to the battlefield tapped."),
        )
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::create_tokens(token("tdm", token_ids::ZOMBIE_DRUID), 1),
            )
            .with_text("Whenever one or more cards leave your graveyard, create a 2/2 black Zombie Druid creature token."),
        )
}
