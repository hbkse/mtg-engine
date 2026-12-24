use crate::helpers::*;
use crate::ids::DIREGRAF_COLOSSUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Diregraf Colossus: This creature enters with a +1/+1 counter on it for each Zombie card in your graveyard.
// Whenever you cast a Zombie spell, create a tapped 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIREGRAF_COLOSSUS,
        "Diregraf Colossus",
        "{2}{B}",
        &["Zombie", "Giant"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: count(
            ObjectFilter::card_in_graveyard()
                .you_control()
                .subtype("Zombie"),
        ),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().subtype("Zombie")),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("soi", token_ids::ZOMBIE_2_2_BLACK)),
                count: mtg_engine_core::effect::Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text(
            "Whenever you cast a Zombie spell, create a tapped 2/2 black Zombie creature token.",
        ),
    )
}
