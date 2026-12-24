use crate::helpers::*;
use crate::ids::THE_ELDER_DRAGON_WAR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Elder Dragon War: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — This Saga deals 2 damage to each creature and each opponent.
// II — Discard any number of cards, then draw that many cards.
// III — Create a 4/4 red Dragon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_ELDER_DRAGON_WAR, "The Elder Dragon War", "{2}{R}{R}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                // Rule 120.4d: all of it at once.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Each(ObjectFilter::creature()),
                        DamageTo::Players(PlayerRef::EachOpponent),
                    ]),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("I — This Saga deals 2 damage to each creature and each opponent."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    Effect::DiscardAnyNumber {
                        player: PlayerRef::Controller,
                        max: None,
                    }
                    .named("discarded"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("discarded"),
                    },
                ]),
            )
            .with_text("II — Discard any number of cards, then draw that many cards."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::create_tokens(token("dmu", token_ids::DRAGON_4_4_RED_FLYING), 1),
            )
            .with_text("III — Create a 4/4 red Dragon creature token with flying."),
        )
}
