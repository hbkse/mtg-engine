use crate::helpers::*;
use crate::ids::VALAKUT_EXPLORATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Valakut Exploration: Landfall — Whenever a land you control enters, exile the top card of your library. You may play that card for as long as it remains exiled.
// At the beginning of your end step, if there are cards exiled with this enchantment, put them into their owner's graveyard, then this enchantment deals that much damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VALAKUT_EXPLORATION, "Valakut Exploration", "{2}{R}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                Effect::seq(vec![
                    Effect::ExileWithSource(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    }).named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: Default::default(),
                    },
                ]),
            )
            .with_text("Landfall — Whenever a land you control enters, exile the top card of your library. You may play that card for as long as it remains exiled."),
        )
        .with_ability(
            Ability::triggered_if(
                mtg_engine_core::ability::Trigger::your_end_step(),
                one_exists(ObjectFilter::card_in_exile().exiled_with_source()),
                vec![],
                Effect::seq(vec![
                    Effect::PutIntoGraveyard(Objects::ExiledWithThis).named("put away"),
                    each_opponent_damage_amount(),
                ]),
            )
            .with_text("At the beginning of your end step, if there are cards exiled with this enchantment, put them into their owner's graveyard, then this enchantment deals that much damage to each opponent."),
        )
}

fn each_opponent_damage_amount() -> Effect {
    Effect::DealDamage {
        from: Objects::This,
        to: mtg_engine_core::effect::DamageTo::Players(PlayerRef::EachOpponent),
        amount: Amount::named("put away"),
    }
}
