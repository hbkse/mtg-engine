use crate::helpers::*;
use crate::ids::TYMARET_CALLS_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Tymaret Calls the Dead: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Mill three cards. Then you may exile a creature or enchantment card from your graveyard. If you do, create a 2/2 black Zombie creature token.
// III — You gain X life and scry X, where X is the number of Zombies you control.
pub fn card() -> CardDefinition {
    let zombies = || count(ObjectFilter::permanent().subtype("Zombie").you_control());
    CardDefinition::saga(TYMARET_CALLS_THE_DEAD, "Tymaret Calls the Dead", "{2}{B}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    },
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::Graveyard,
                        filter: ObjectFilter::card_in_graveyard()
                            .you_own()
                            .any_type(&[CardType::Creature, CardType::Enchantment]),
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
            .with_text("I, II — Mill three cards. Then you may exile a creature or enchantment card from your graveyard. If you do, create a 2/2 black Zombie creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: zombies(),
                    },
                    Effect::Scry(zombies()),
                ]),
            )
            .with_text("III — You gain X life and scry X, where X is the number of Zombies you control."),
        )
}
