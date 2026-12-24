use crate::helpers::*;
use crate::ids::NEFARIOUS_LICH;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nefarious Lich: If damage would be dealt to you, exile that many cards from your graveyard instead. If you can't, you lose the game.
// If you would gain life, draw that many cards instead.
// When this enchantment leaves the battlefield, you lose the game.
pub fn card() -> CardDefinition {
    let cards = || ObjectFilter::card_in_graveyard().you_own();
    let lose = || Effect::LoseGame {
        player: PlayerRef::Controller,
    };
    let exile = || {
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: cards(),
                count: Amount::EventAmount,
                add_to_chosen: false,
                per_type: false,
                up_to: false,
                together: vec![],
            }
            .named("chosen"),
            Effect::exile(Objects::named("chosen")),
        ])
    };
    CardDefinition::enchantment(NEFARIOUS_LICH, "Nefarious Lich", "{B}{B}{B}{B}")
        // Rule 614.1a. "If you can't": the damage is more than the cards there.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::Effect(Box::new(Effect::if_else(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(Box::new(count(cards())), Box::new(Amount::EventAmount)),
                    n: 0,
                },
                exile(),
                lose(),
            ))),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::life_gained(Who::You),
            instead: Instead::Effect(Box::new(Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            })),
        }))
        .with_ability(
            Ability::triggered(Trigger::this_leaves(), vec![], lose())
                .with_text("When this enchantment leaves the battlefield, you lose the game."),
        )
}
