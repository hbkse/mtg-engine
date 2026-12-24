use crate::helpers::token;
use crate::ids::WIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Wight: This creature enters tapped.
// Life Drain — Whenever a creature dealt damage by this creature this turn dies, create a tapped 2/2 black Zombie creature token and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIGHT, "Wight", "{1}{B}", &["Zombie", "Soldier"], 3, 2)
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().events_this_turn(
                    EventFilter::new(EventKind::DamageDealt).source(ObjectFilter::attached_self()),
                    EventRole::Object,
                )),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("afr", token_ids::ZOMBIE_2_2_BLACK)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                    Effect::exile(Objects::Triggering),
                ]),
            )
            .with_text("Life Drain — Whenever a creature dealt damage by this creature this turn dies, create a tapped 2/2 black Zombie creature token and exile that card."),
        )
}
