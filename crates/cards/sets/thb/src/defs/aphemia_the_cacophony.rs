use crate::helpers::*;
use crate::ids::APHEMIA_THE_CACOPHONY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Aphemia, the Cacophony: Flying
// At the beginning of your end step, you may exile an enchantment card from your graveyard. If you do, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHEMIA_THE_CACOPHONY,
        "Aphemia, the Cacophony",
        "{1}{B}",
        &["Harpy"],
        2,
        1,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Enchantment),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("taken"),
                        n: 1,
                    },
                    Effect::create_tokens(token("thb", token_ids::ZOMBIE_2_2_BLACK), 1),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, you may exile an enchantment card from your graveyard. If you do, create a 2/2 black Zombie creature token."),
    )
}
